//! Tareas del repositorio: `cargo xtask <tarea>`.

mod arch_check;
mod verify;

use std::{env, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let success = match env::args().nth(1).as_deref() {
        Some("arch-check") => arch_check::run(&root),
        Some("verify") => verify::run(&root),
        _ => {
            eprintln!("uso: cargo xtask <arch-check|verify>");
            return ExitCode::from(2);
        }
    };
    if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
