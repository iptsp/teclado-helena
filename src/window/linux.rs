//! Janela do QR code no Linux, em Wayland ou X11, com as bibliotecas `winit` e `softbuffer`.

use std::{num::NonZeroU32, sync::Arc};

use font8x8::{UnicodeFonts, BASIC_FONTS, LATIN_FONTS};
use qrcode_generator::{
    qr::{Encoder, ErrorCorrection},
    Renderer,
};
use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    platform::wayland::WindowAttributesExtWayland,
    window::{Window, WindowId},
};

const APP_ID: &str = "teclado-helena";
const WIDTH: usize = 480;
const HEIGHT: usize = 460;
const QR_SIZE: usize = 380;
const QR_TOP: usize = 10;
const TEXT_TOP: usize = 392;
const TEXT_SCALE: usize = 2;
const LINE_HEIGHT: usize = 22;
const GLYPH_SIZE: usize = 8;

const WHITE: u32 = 0x00FF_FFFF;
const BLACK: u32 = 0;

/// Desenha o conteúdo da janela em pixels `0RGB`, no tamanho `WIDTH` x `HEIGHT`.
fn draw(ip_url: &str, warning: &[&str]) -> Vec<u32> {
    let mut pixels = vec![WHITE; WIDTH * HEIGHT];

    let symbol = Encoder::new(ErrorCorrection::Low)
        .encode_text(ip_url)
        .unwrap();
    let qr_code = Renderer::new(&symbol, QR_SIZE).to_luma8().unwrap();
    let left = (WIDTH - QR_SIZE) / 2;
    for (y, row) in qr_code.chunks_exact(QR_SIZE).enumerate() {
        for (x, &luma) in row.iter().enumerate() {
            pixels[(QR_TOP + y) * WIDTH + left + x] = u32::from(luma) * 0x01_01_01;
        }
    }

    for (line, text) in std::iter::once(&ip_url).chain(warning).enumerate() {
        draw_text(&mut pixels, text, TEXT_TOP + line * LINE_HEIGHT);
    }
    pixels
}

/// Desenha uma linha de texto centralizada.
fn draw_text(pixels: &mut [u32], text: &str, top: usize) {
    let glyph_width = GLYPH_SIZE * TEXT_SCALE;
    let left = WIDTH.saturating_sub(text.chars().count() * glyph_width) / 2;
    for (index, char) in text.chars().enumerate() {
        let Some(glyph) = BASIC_FONTS.get(char).or_else(|| LATIN_FONTS.get(char)) else {
            continue;
        };
        for y in 0..glyph_width {
            for x in 0..glyph_width {
                let column = left + index * glyph_width + x;
                if column < WIDTH && glyph[y / TEXT_SCALE] >> (x / TEXT_SCALE) & 1 == 1 {
                    pixels[(top + y) * WIDTH + column] = BLACK;
                }
            }
        }
    }
}

struct App {
    pixels: Vec<u32>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
}

impl App {
    /// Copia o conteúdo para a janela, ampliando conforme a escala da tela.
    fn render(&mut self) {
        let Some(surface) = &mut self.surface else {
            return;
        };
        let size = surface.window().inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        surface.resize(width, height).unwrap();
        let (width, height) = (size.width as usize, size.height as usize);
        let mut buffer = surface.buffer_mut().unwrap();
        for y in 0..height {
            let row = y * HEIGHT / height * WIDTH;
            for x in 0..width {
                buffer[y * width + x] = self.pixels[row + x * WIDTH / width];
            }
        }
        buffer.present().unwrap();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // O nome associa a janela ao ícone do arquivo .desktop.
        let attributes = Window::default_attributes()
            .with_title("Teclado Helena")
            .with_inner_size(LogicalSize::new(WIDTH as u32, HEIGHT as u32))
            .with_resizable(false)
            .with_name(APP_ID, APP_ID);
        let window = Arc::new(event_loop.create_window(attributes).unwrap());
        let context = Context::new(window.clone()).unwrap();
        self.surface = Some(Surface::new(&context, window).unwrap());
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::RedrawRequested => self.render(),
            WindowEvent::CloseRequested => event_loop.exit(),
            _ => {}
        }
    }
}

/// Exibe a janela com o QR code e o endereço, até o usuário fechá-la.
pub fn create_window(ip: String) {
    let warning: &[&str] = match crate::input::check_access() {
        Ok(()) => &[],
        Err(error) => {
            eprintln!("{error}");
            &["Sem acesso ao teclado.", "Reinicie o computador."]
        }
    };
    let mut app = App {
        pixels: draw(&ip, warning),
        surface: None,
    };
    EventLoop::new().unwrap().run_app(&mut app).unwrap();
}
