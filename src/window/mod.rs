//! Janela do QR code.
//!
//! Cada sistema operacional tem a sua implementação, com a mesma interface.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::create_window;
#[cfg(windows)]
pub use windows::create_window;
