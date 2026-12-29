//! Garantia de uma única instância do programa.
//!
//! Cada sistema operacional tem a sua implementação, com a mesma interface.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::acquire_single_instance;
#[cfg(windows)]
pub use windows::acquire_single_instance;
