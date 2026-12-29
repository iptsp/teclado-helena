//! Teclado e mouse virtuais.
//!
//! Cada sistema operacional tem a sua implementação, com a mesma interface.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::{check_access, Input};
#[cfg(windows)]
pub use windows::Input;
