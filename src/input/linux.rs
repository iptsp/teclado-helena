//! Teclado e mouse virtuais no Linux.
//!
//! No Wayland, usa um dispositivo virtual do kernel (`/dev/uinput`), que funciona em
//! qualquer ambiente gráfico sem pedir confirmação ao usuário. O acesso ao dispositivo é
//! dado pela regra udev instalada com o pacote.
//!
//! No X11, usa a extensão XTEST, que não exige permissão alguma.
//!
//! Nos dois casos as teclas são enviadas pela posição física no teclado ABNT2, o que
//! preserva as teclas mortas (`~` seguido de `a` resulta em `ã`).

use std::{
    env, io,
    sync::{Mutex, MutexGuard, OnceLock},
    thread::sleep,
    time::Duration,
};

use evdev::{
    uinput::VirtualDevice, AttributeSet, EventType, InputEvent, KeyCode, RelativeAxisCode,
};
use x11rb::{
    connection::Connection,
    errors::ReplyError,
    protocol::{
        xproto::{
            Window, BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, KEY_PRESS_EVENT, KEY_RELEASE_EVENT,
            MOTION_NOTIFY_EVENT,
        },
        xtest::ConnectionExt,
    },
    rust_connection::RustConnection,
};

use crate::actions::ButtonState;

/// Tempo para o ambiente gráfico reconhecer o dispositivo recém-criado.
const DEVICE_SETUP_TIME: Duration = Duration::from_millis(500);
/// Intervalo entre os eventos de um texto, para não encher a fila do dispositivo.
const TEXT_EVENT_INTERVAL: Duration = Duration::from_millis(2);
/// Diferença entre os códigos de tecla do X11 e os do kernel.
const X11_KEYCODE_OFFSET: u16 = 8;
const X11_LEFT_BUTTON: u8 = 1;
const X11_SCROLL_UP: u8 = 4;
const X11_SCROLL_DOWN: u8 = 5;

static DEVICE: OnceLock<Result<Mutex<VirtualDevice>, String>> = OnceLock::new();

fn is_wayland() -> bool {
    env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty())
}

/// Dispositivo virtual, criado no primeiro uso e mantido até o fim do programa.
fn device() -> Result<MutexGuard<'static, VirtualDevice>, &'static str> {
    DEVICE
        .get_or_init(|| {
            let device = create_device().map_err(|error| format!("/dev/uinput: {error}"))?;
            sleep(DEVICE_SETUP_TIME);
            Ok(Mutex::new(device))
        })
        .as_ref()
        .map(|device| device.lock().unwrap_or_else(|error| error.into_inner()))
        .map_err(String::as_str)
}

fn create_device() -> io::Result<VirtualDevice> {
    let mut keys = KEYS
        .iter()
        .map(|&(_, code)| code)
        .collect::<AttributeSet<KeyCode>>();
    keys.insert(KeyCode::BTN_LEFT);
    keys.insert(KeyCode::BTN_RIGHT);
    let axes = AttributeSet::from_iter([
        RelativeAxisCode::REL_X,
        RelativeAxisCode::REL_Y,
        RelativeAxisCode::REL_WHEEL,
    ]);
    VirtualDevice::builder()?
        .name("Teclado Helena")
        .with_keys(&keys)?
        .with_relative_axes(&axes)?
        .build()
}

/// Prepara o teclado e o mouse virtuais, informando o motivo caso não seja possível.
pub fn check_access() -> Result<(), &'static str> {
    if is_wayland() {
        device().map(drop)
    } else {
        Ok(())
    }
}

/// Conexão com o servidor X11, para simular eventos pela extensão XTEST.
struct X11 {
    connection: RustConnection,
    root: Window,
}

impl X11 {
    fn new() -> Self {
        let (connection, screen) = x11rb::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        Self { connection, root }
    }

    fn send(&self, event: u8, detail: u8, dx: i16, dy: i16) -> Result<(), ReplyError> {
        self.connection
            .xtest_fake_input(event, detail, x11rb::CURRENT_TIME, self.root, dx, dy, 0)?
            .check()
    }

    fn button(&self, button: u8, state: ButtonState) -> Result<(), ReplyError> {
        let event = match state {
            ButtonState::Press => BUTTON_PRESS_EVENT,
            ButtonState::Release => BUTTON_RELEASE_EVENT,
        };
        self.send(event, button, 0, 0)
    }

    fn key(&self, key: KeyCode, state: ButtonState) -> Result<(), ReplyError> {
        if key == KeyCode::BTN_LEFT {
            return self.button(X11_LEFT_BUTTON, state);
        }
        let event = match state {
            ButtonState::Press => KEY_PRESS_EVENT,
            ButtonState::Release => KEY_RELEASE_EVENT,
        };
        self.send(event, (key.code() + X11_KEYCODE_OFFSET) as u8, 0, 0)
    }

    fn move_mouse(&self, dx: i32, dy: i32) -> Result<(), ReplyError> {
        const RELATIVE: u8 = 1;
        let clamp = |delta: i32| delta.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
        self.send(MOTION_NOTIFY_EVENT, RELATIVE, clamp(dx), clamp(dy))
    }

    fn scroll(&self, amount: i32) -> Result<(), ReplyError> {
        let button = if amount < 0 {
            X11_SCROLL_UP
        } else {
            X11_SCROLL_DOWN
        };
        for _ in 0..amount.unsigned_abs() {
            self.button(button, ButtonState::Press)?;
            self.button(button, ButtonState::Release)?;
        }
        Ok(())
    }
}

enum Backend {
    Uinput,
    X11(X11),
}

impl Backend {
    fn key(&self, key: KeyCode, state: ButtonState) {
        match self {
            Self::Uinput => {
                let value = i32::from(state == ButtonState::Press);
                emit(&[InputEvent::new(EventType::KEY.0, key.code(), value)]);
            }
            Self::X11(x11) => log_error(x11.key(key, state)),
        }
    }
}

/// Teclado e mouse virtuais de uma conexão.
pub struct Input {
    backend: Backend,
    /// Teclas e botões pressionados por esta conexão, para soltar quando ela terminar.
    held: Vec<KeyCode>,
}

fn log_error<E: std::fmt::Display>(result: Result<(), E>) {
    if let Err(error) = result {
        eprintln!("{error}");
    }
}

fn emit(events: &[InputEvent]) {
    match device() {
        Ok(mut device) => log_error(device.emit(events)),
        Err(error) => eprintln!("{error}"),
    }
}

fn relative(axis: RelativeAxisCode, value: i32) -> InputEvent {
    InputEvent::new(EventType::RELATIVE.0, axis.0, value)
}

impl Input {
    pub fn new() -> Self {
        let backend = if is_wayland() {
            Backend::Uinput
        } else {
            Backend::X11(X11::new())
        };
        Self {
            backend,
            held: Vec::new(),
        }
    }

    pub fn move_mouse(&mut self, dx: i32, dy: i32) {
        match &self.backend {
            Backend::Uinput => emit(&[
                relative(RelativeAxisCode::REL_X, dx),
                relative(RelativeAxisCode::REL_Y, dy),
            ]),
            Backend::X11(x11) => log_error(x11.move_mouse(dx, dy)),
        }
    }

    pub fn left_button(&mut self, state: ButtonState) {
        self.press_or_release(KeyCode::BTN_LEFT, state);
    }

    /// Rola verticalmente; valores positivos rolam para baixo.
    pub fn scroll(&mut self, amount: i32) {
        match &self.backend {
            Backend::Uinput => emit(&[relative(RelativeAxisCode::REL_WHEEL, -amount)]),
            Backend::X11(x11) => log_error(x11.scroll(amount)),
        }
    }

    pub fn key(&mut self, key: &str, state: ButtonState) -> Result<(), &'static str> {
        self.press_or_release(get_key(key)?, state);
        Ok(())
    }

    pub fn text(&mut self, text: &str) {
        for char in text.chars() {
            match strokes(char) {
                Some(strokes) => strokes
                    .into_iter()
                    .for_each(|stroke| self.type_stroke(stroke)),
                None => println!("Unsupported character: {char:?}"),
            }
        }
    }

    fn press_or_release(&mut self, key: KeyCode, state: ButtonState) {
        self.held.retain(|&other| other != key);
        if state == ButtonState::Press {
            self.held.push(key);
        }
        self.backend.key(key, state);
    }

    fn type_stroke(&self, (key, shift): Stroke) {
        let mut events = vec![(key, ButtonState::Press), (key, ButtonState::Release)];
        if shift {
            events.insert(0, (KeyCode::KEY_LEFTSHIFT, ButtonState::Press));
            events.push((KeyCode::KEY_LEFTSHIFT, ButtonState::Release));
        }
        for (key, state) in events {
            self.backend.key(key, state);
            sleep(TEXT_EVENT_INTERVAL);
        }
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        for &key in &self.held {
            self.backend.key(key, ButtonState::Release);
        }
    }
}

/// Uma tecla, com ou sem shift, usada para compor um texto.
type Stroke = (KeyCode, bool);

/// Teclas que produzem o caractere no teclado ABNT2, incluindo a tecla morta do acento.
///
/// Cobre os caracteres do português usados nas sugestões de palavras.
fn strokes(char: char) -> Option<Vec<Stroke>> {
    let lower = char.to_lowercase().next()?;
    let shift = char != lower;
    let (accent, base) = match lower {
        'á' | 'é' | 'í' | 'ó' | 'ú' => (Some(("acute", false)), lower),
        'à' | 'è' | 'ì' | 'ò' | 'ù' => (Some(("acute", true)), lower),
        'ã' | 'õ' => (Some(("tilde", false)), lower),
        'â' | 'ê' | 'î' | 'ô' | 'û' => (Some(("tilde", true)), lower),
        'ü' => (Some(("6", true)), lower),
        _ => (None, lower),
    };
    let key = match base {
        'á' | 'à' | 'ã' | 'â' => "a",
        'é' | 'è' | 'ê' => "e",
        'í' | 'ì' | 'î' => "i",
        'ó' | 'ò' | 'õ' | 'ô' => "o",
        'ú' | 'ù' | 'û' | 'ü' => "u",
        'ç' => "cedilla",
        ' ' => "space",
        '-' => "minus",
        'a'..='z' | '0'..='9' => &base.to_string(),
        _ => return None,
    };
    let mut strokes = Vec::with_capacity(2);
    if let Some((accent, shift)) = accent {
        strokes.push((get_key(accent).ok()?, shift));
    }
    strokes.push((get_key(key).ok()?, shift));
    Some(strokes)
}

/// Converte o nome de uma tecla, enviado pelo cliente, na posição dela no teclado ABNT2.
fn get_key(name: &str) -> Result<KeyCode, &'static str> {
    KEYS.iter()
        .find(|&&(key, _)| key == name)
        .map(|&(_, code)| code)
        .ok_or("Unknown key")
}

const KEYS: &[(&str, KeyCode)] = &[
    ("esc", KeyCode::KEY_ESC),
    ("1", KeyCode::KEY_1),
    ("2", KeyCode::KEY_2),
    ("3", KeyCode::KEY_3),
    ("4", KeyCode::KEY_4),
    ("5", KeyCode::KEY_5),
    ("6", KeyCode::KEY_6),
    ("7", KeyCode::KEY_7),
    ("8", KeyCode::KEY_8),
    ("9", KeyCode::KEY_9),
    ("0", KeyCode::KEY_0),
    ("minus", KeyCode::KEY_MINUS),
    ("equals", KeyCode::KEY_EQUAL),
    ("quote", KeyCode::KEY_GRAVE),
    ("slash", KeyCode::KEY_RO),
    ("semicolon", KeyCode::KEY_SLASH),
    ("comma", KeyCode::KEY_COMMA),
    ("period", KeyCode::KEY_DOT),
    ("tilde", KeyCode::KEY_APOSTROPHE),
    ("acute", KeyCode::KEY_LEFTBRACE),
    ("delete", KeyCode::KEY_DELETE),
    ("backspace", KeyCode::KEY_BACKSPACE),
    ("q", KeyCode::KEY_Q),
    ("w", KeyCode::KEY_W),
    ("e", KeyCode::KEY_E),
    ("r", KeyCode::KEY_R),
    ("t", KeyCode::KEY_T),
    ("y", KeyCode::KEY_Y),
    ("u", KeyCode::KEY_U),
    ("i", KeyCode::KEY_I),
    ("o", KeyCode::KEY_O),
    ("p", KeyCode::KEY_P),
    ("a", KeyCode::KEY_A),
    ("s", KeyCode::KEY_S),
    ("d", KeyCode::KEY_D),
    ("f", KeyCode::KEY_F),
    ("g", KeyCode::KEY_G),
    ("h", KeyCode::KEY_H),
    ("j", KeyCode::KEY_J),
    ("k", KeyCode::KEY_K),
    ("l", KeyCode::KEY_L),
    ("enter", KeyCode::KEY_ENTER),
    ("z", KeyCode::KEY_Z),
    ("x", KeyCode::KEY_X),
    ("c", KeyCode::KEY_C),
    ("v", KeyCode::KEY_V),
    ("b", KeyCode::KEY_B),
    ("n", KeyCode::KEY_N),
    ("m", KeyCode::KEY_M),
    ("up-arrow", KeyCode::KEY_UP),
    ("ctrl", KeyCode::KEY_LEFTCTRL),
    ("alt", KeyCode::KEY_LEFTALT),
    ("space", KeyCode::KEY_SPACE),
    ("left-arrow", KeyCode::KEY_LEFT),
    ("home", KeyCode::KEY_HOME),
    ("down-arrow", KeyCode::KEY_DOWN),
    ("right-arrow", KeyCode::KEY_RIGHT),
    ("end", KeyCode::KEY_END),
    ("cedilla", KeyCode::KEY_SEMICOLON),
    ("shift", KeyCode::KEY_LEFTSHIFT),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_accents_with_dead_keys() {
        assert_eq!(
            strokes('Ã'),
            Some(vec![
                (KeyCode::KEY_APOSTROPHE, false),
                (KeyCode::KEY_A, true)
            ])
        );
        assert_eq!(strokes('ç'), Some(vec![(KeyCode::KEY_SEMICOLON, false)]));
        assert_eq!(strokes('€'), None);
    }

    #[test]
    fn covers_every_character_of_the_word_list() {
        let words = include_str!("../../client/src/dataset/wordsList");
        for char in words.trim_start_matches('\u{feff}').chars() {
            assert!(char == '\n' || strokes(char).is_some(), "{char:?}");
        }
    }

    #[test]
    fn knows_every_key_of_the_client() {
        let html = include_str!("../../client/src/index.html");
        for part in html.split("data-key=\"").skip(1) {
            let name = part.split('"').next().unwrap();
            assert!(get_key(name).is_ok(), "{name}");
        }
    }
}
