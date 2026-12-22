use std::{env, path::Path, process::Command, time::Instant};

use crate::arch_check;

const STEPS: &[&[&str]] = &[
    &["fmt", "--all", "--check"],
    &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--",
        "-D",
        "warnings",
    ],
    &["test", "--workspace", "--locked"],
];

/// Ejecuta los pasos en orden y se detiene en el primer fallo.
pub fn run(root: &Path) -> bool {
    let started = Instant::now();
    let success = STEPS.iter().all(|args| cargo(root, args)) && arch_check::run(root);
    let result = if success { "correcto" } else { "falló" };
    println!(
        "verify: {result} en {:.1} s",
        started.elapsed().as_secs_f64()
    );
    success
}

fn cargo(root: &Path, args: &[&str]) -> bool {
    println!("verify: cargo {}", args.join(" "));
    let program = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    Command::new(program)
        .args(args)
        .current_dir(root)
        .status()
        .is_ok_and(|status| status.success())
}
