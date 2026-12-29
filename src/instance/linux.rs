//! Instância única no Linux, por uma trava de arquivo.

use std::{env, fs::File, path::PathBuf};

/// Mantém a trava enquanto existir; o sistema a libera quando o processo termina.
pub struct InstanceGuard(#[allow(dead_code)] File);

pub fn acquire_single_instance() -> InstanceGuard {
    let dir = env::var_os("XDG_RUNTIME_DIR").map_or_else(env::temp_dir, PathBuf::from);
    let file = File::create(dir.join("teclado-helena.lock"))
        .expect("failed to create the single-instance lock");
    if file.try_lock().is_err() {
        eprintln!("another Teclado Helena instance is already running");
        std::process::exit(1);
    }
    InstanceGuard(file)
}
