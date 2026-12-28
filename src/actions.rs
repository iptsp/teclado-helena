//! # Processamento de ações enviadas pelo cliente
//!
//! Módulo para processar e simular ações do usuário como movimento do mouse, cliques, roda do mouse e teclas do teclado.

use crate::input::Input;
use serde::{Deserialize, Serialize};

/// Um enum representando todas as ações possíveis que o usuário pode enviar.
/// 
/// Cada ação pode ser serializada e desserializada em JSON.
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "action", content = "data")]
pub enum InputAction {
    /// Representa uma ação de movimento do mouse com os deltas especificados
    MouseMove {
        /// A movimentação na direção X
        dx: i32,
        /// A movimentação na direção Y
        dy: i32,
    },
    /// Representa uma ação de clique do mouse
    MouseClick {
        /// O botão que está sendo clicado
        button: MouseButton,
        /// O estado do botão (pressionado ou soltado)
        state: ButtonState,
    },
    /// Representa uma ação de rolagem da roda do mouse
    MouseScroll {
        /// A direção de rolagem
        direction: ScrollDirection,
        /// A quantidade de rolagem
        amount: i32,
    },
    /// Representa uma ação de pressionamento de tecla
    KeyPress {
        /// A tecla representada em uma string
        key: String,
        /// O estado da tecla (pressionada ou soltada)
        state: ButtonState,
    },
    /// Representa uma ação de entrada de texto
    StringInput {
        /// O texto a ser inserido
        text: String,
    },
}

/// Representa os botões do mouse esquerdo e direito
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum MouseButton {
    Left,
    Right,
}

/// Representa o estado do botão de mouse ou da tecla do teclado
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ButtonState {
    Press,
    Release,
}

/// Representa as possíveis direções de rolagem da roda do mouse
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ScrollDirection {
    Up,
    Down,
}

/// Desserializa uma string JSON em um [`InputAction`].
///
/// # Parâmetros
///
/// * `json` - Uma string slice que contém a string JSON a ser desserializada.
///
/// # Retorno
///
/// Esta função retorna um Result com [`InputAction`] caso seja bem-sucedida, ou [`serde_json::Error`] caso a desserialização falhe.
///
/// # Exemplo
///
/// ```
/// let json = r#"{ "action": "MouseMove", "data": { "dx": 10, "dy": 5 } }"#;
/// let action = deserialize_action(json).unwrap();
/// ```
pub fn deserialize_action(json: &str) -> Result<InputAction, serde_json::Error> {
    serde_json::from_str(json)
}

/// Simula um movimento de mouse relativo
///
/// # Parâmetros
///
/// * `dx` - O delta a mover na direção X.
/// * `dy` - O delta a mover na direção Y.
/// * `input` - Uma referência mutável para um objeto [`Input`] para simular a ação.
///
/// # Exemplo
///
/// ```
/// let mut input = Input::new();
/// process_mouse_move(10, 5, input);
/// // Isso moverá o mouse por (10, 5)
/// ```
pub fn process_mouse_move(dx: i32, dy: i32, input: &mut Input) {
    println!("Move mouse by ({}, {})", dx, dy);
    input.move_mouse(dx, dy);
}

/// Simula uma ação de clique
///
/// # Parâmetros
///
/// * `button` - O botão [`MouseButton`] que foi clicado.
/// * `state` - O estado [`ButtonState`] do botão.
/// * `input` - Uma referência mutável para um objeto [`Input`] para simular a ação.
///
/// # Exemplo
///
/// ```
/// let mut input = Input::new();
/// process_mouse_click(MouseButton::Left, ButtonState::Press, input);
/// // Isso simulará um pressionamento do botão esquerdo do mouse
/// 
/// process_mouse_click(MouseButton::Left, ButtonState::Release, input);
/// // Isso simulará um soltamento do botão esquerdo do mouse
/// ```
pub fn process_mouse_click(button: MouseButton, state: ButtonState, input: &mut Input) {
    match (button, state) {
        (MouseButton::Left, ButtonState::Press) => {
            println!("Press left button");
            input.left_button(ButtonState::Press);
        }
        (MouseButton::Left, ButtonState::Release) => {
            println!("Release left button");
            input.left_button(ButtonState::Release);
        }
        (MouseButton::Right, ButtonState::Press) => println!("Press right button"),
        (MouseButton::Right, ButtonState::Release) => println!("Release right button"),
    }
}

/// Processa uma ação de rolagem da roda do mouse
///
/// # Parâmetros
///
/// * `direction` - A direção [`ScrollDirection`] de rolagem da roda do mouse.
/// * `amount` - A quantidade de scroll a ser aplicada.
/// * `input` - Uma referência mutável para um objeto [`Input`] para simular a ação.
///
/// # Exemplo
///
/// ```
/// let mut input = Input::new();
/// process_scroll(ScrollDirection::Up, 3, input);
/// // Isso simulará uma rolagem da roda de mouse para cima de 3 unidades
/// ```
pub fn process_scroll(direction: ScrollDirection, amount: i32, input: &mut Input) {
    match direction {
        ScrollDirection::Up => {
            println!("Scroll up by {}", amount);
            input.scroll(-amount);
        }
        ScrollDirection::Down => {
            println!("Scroll down by {}", amount);
            input.scroll(amount);
        }
    }
}

/// Simula um pressionamento de tecla
///
/// # Parâmetros
///
/// * `key` - A tecla representada em uma string.
/// * `state` - O estado [`ButtonState`] da tecla (pressionado ou soltado).
/// * `input` - Uma referência mutável para um objeto [`Input`] para simular a ação.
///
/// # Exemplo
///
/// ```
/// let mut input = Input::new();
/// process_key_press("a".to_string(), ButtonState::Press, input);
/// // Isso simulará o pressionamento da tecla 'a'
/// ```
pub fn process_key_press(key: String, state: ButtonState, input: &mut Input) {
    match state {
        ButtonState::Press => println!("Press {:?} key", key),
        ButtonState::Release => println!("Release {:?} key", key),
    }
    if input.key(&key, state).is_err() {
        println!("Unknown key");
    }
}

/// Simula uma inserção de texto
///
/// # Parâmetros
/// * `text` - O texto a ser inserido.
///
/// # Exemplo
///
/// ```
/// let mut input = Input::new();
/// process_string_input("Hello, World!".to_string(), input);
/// ```
pub fn process_string_input(text: String, input: &mut Input) {
    println!("Input text: {}", text);
    input.text(&text);
}

/// Processa uma ação de entrada do usuário
///
/// # Parâmetros
///
/// * `action` - A ação [`InputAction`] a ser processada.
/// * `input` - Uma referência mutável para um objeto [`Input`] para simular a ação.
///
/// # Exemplo
///
/// ```
/// let mut input = Input::new();
/// let action = InputAction::MouseMove { dx: 10, dy: 5 };
/// process_action(action, input);
/// // Isso moverá o mouse por (10, 5)
/// ```
pub fn process_action(action: InputAction, input: &mut Input) {
    match action {
        InputAction::MouseMove { dx, dy } => process_mouse_move(dx, dy, input),
        InputAction::MouseClick { button, state } => process_mouse_click(button, state, input),
        InputAction::MouseScroll { direction, amount } => process_scroll(direction, amount, input),
        InputAction::KeyPress { key, state } => process_key_press(key, state, input),
        InputAction::StringInput { text } => process_string_input(text, input),
    }
}
