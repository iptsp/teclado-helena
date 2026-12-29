//! Teclado e mouse virtuais no Windows, pela biblioteca `enigo`.

use enigo::{Axis, Coordinate, Direction, Enigo, Keyboard, Mouse, Settings};

use crate::actions::ButtonState;

/// Teclado e mouse virtuais de uma conexão.
pub struct Input(Enigo);

fn direction(state: ButtonState) -> Direction {
    match state {
        ButtonState::Press => Direction::Press,
        ButtonState::Release => Direction::Release,
    }
}

impl Input {
    pub fn new() -> Self {
        Self(Enigo::new(&Settings::default()).unwrap())
    }

    pub fn move_mouse(&mut self, dx: i32, dy: i32) {
        self.0.move_mouse(dx, dy, Coordinate::Rel).unwrap();
    }

    pub fn left_button(&mut self, state: ButtonState) {
        self.0.button(enigo::Button::Left, direction(state)).unwrap();
    }

    /// Rola verticalmente; valores positivos rolam para baixo.
    pub fn scroll(&mut self, amount: i32) {
        self.0.scroll(amount, Axis::Vertical).unwrap();
    }

    pub fn key(&mut self, key: &str, state: ButtonState) -> Result<(), &'static str> {
        self.0.key(get_key(key)?, direction(state)).unwrap();
        Ok(())
    }

    pub fn text(&mut self, text: &str) {
        self.0.text(text).unwrap();
    }
}

/// Converte uma representação em string de uma tecla em um [`enigo::Key`].
///
/// # Parâmetros
///
/// * `key` - Uma string representando a tecla.
///
/// # Retorno
///
/// Esta função retorna a tecla [`enigo::Key`] caso conhecida,
/// ou um erro `&'static str` caso a tecla não seja encontrada.
///
/// # Exemplo
///
/// ```
/// let key = get_key("a").unwrap();
/// ```
fn get_key(key: &str) -> Result<enigo::Key, &'static str> {
    match key {
        "esc" => Ok(enigo::Key::Escape),
        "1" => Ok(enigo::Key::Num1),
        "2" => Ok(enigo::Key::Num2),
        "3" => Ok(enigo::Key::Num3),
        "4" => Ok(enigo::Key::Num4),
        "5" => Ok(enigo::Key::Num5),
        "6" => Ok(enigo::Key::Num6),
        "7" => Ok(enigo::Key::Num7),
        "8" => Ok(enigo::Key::Num8),
        "9" => Ok(enigo::Key::Num9),
        "0" => Ok(enigo::Key::Num0),
        "minus" => Ok(enigo::Key::Unicode('-')),
        "equals" => Ok(enigo::Key::Unicode('=')),
        "quote" => Ok(enigo::Key::Unicode('\'')),
        "slash" => Ok(enigo::Key::AbntC1),
        "semicolon" => Ok(enigo::Key::Unicode(';')),
        "comma" => Ok(enigo::Key::Unicode(',')),
        "period" => Ok(enigo::Key::Unicode('.')),
        "tilde" => Ok(enigo::Key::Unicode('~')),
        "acute" => Ok(enigo::Key::Unicode('´')),
        "delete" => Ok(enigo::Key::Delete),
        "backspace" => Ok(enigo::Key::Backspace),
        "q" => Ok(enigo::Key::Q),
        "w" => Ok(enigo::Key::W),
        "e" => Ok(enigo::Key::E),
        "r" => Ok(enigo::Key::R),
        "t" => Ok(enigo::Key::T),
        "y" => Ok(enigo::Key::Y),
        "u" => Ok(enigo::Key::U),
        "i" => Ok(enigo::Key::I),
        "o" => Ok(enigo::Key::O),
        "p" => Ok(enigo::Key::P),
        "a" => Ok(enigo::Key::A),
        "s" => Ok(enigo::Key::S),
        "d" => Ok(enigo::Key::D),
        "f" => Ok(enigo::Key::F),
        "g" => Ok(enigo::Key::G),
        "h" => Ok(enigo::Key::H),
        "j" => Ok(enigo::Key::J),
        "k" => Ok(enigo::Key::K),
        "l" => Ok(enigo::Key::L),
        "enter" => Ok(enigo::Key::Return),
        "z" => Ok(enigo::Key::Z),
        "x" => Ok(enigo::Key::X),
        "c" => Ok(enigo::Key::C),
        "v" => Ok(enigo::Key::V),
        "b" => Ok(enigo::Key::B),
        "n" => Ok(enigo::Key::N),
        "m" => Ok(enigo::Key::M),
        "up-arrow" => Ok(enigo::Key::UpArrow),
        "ctrl" => Ok(enigo::Key::Control),
        "alt" => Ok(enigo::Key::Alt),
        "space" => Ok(enigo::Key::Space),
        "left-arrow" => Ok(enigo::Key::LeftArrow),
        "home" => Ok(enigo::Key::Home),
        "down-arrow" => Ok(enigo::Key::DownArrow),
        "right-arrow" => Ok(enigo::Key::RightArrow),
        "end" => Ok(enigo::Key::End),
        "cedilla" => Ok(enigo::Key::OEM1),
        "shift" => Ok(enigo::Key::Shift),
        _ => Err("Unknown key"),
    }
}
