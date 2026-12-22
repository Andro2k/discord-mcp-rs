//! Comprueba que ninguna capa use módulos o librerías que no le corresponden.

use std::{fs, io, path::Path};

/// (ruta dentro de `src`, referencias prohibidas)
const RULES: &[(&str, &[&str])] = &[
    (
        "domain",
        &[
            "application::",
            "infrastructure::",
            "server::",
            "reqwest::",
            "rmcp::",
        ],
    ),
    (
        "application",
        &["infrastructure::", "server::", "reqwest::", "rmcp::"],
    ),
    ("infrastructure", &["application::", "server::", "rmcp::"]),
    ("server.rs", &["infrastructure::", "reqwest::"]),
];

pub fn run(root: &Path) -> bool {
    let mut problems = Vec::new();
    for (layer, forbidden) in RULES {
        let path = root.join("src").join(layer);
        if let Err(error) = scan(&path, forbidden, &mut problems) {
            problems.push(format!("{}: {error}", path.display()));
        }
    }
    for problem in &problems {
        eprintln!("arch-check: {problem}");
    }
    if problems.is_empty() {
        println!("arch-check: sin problemas");
    }
    problems.is_empty()
}

fn scan(path: &Path, forbidden: &[&str], problems: &mut Vec<String>) -> io::Result<()> {
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            scan(&entry?.path(), forbidden, problems)?;
        }
        return Ok(());
    }
    for reference in violations(&fs::read_to_string(path)?, forbidden) {
        problems.push(format!("{} usa `{reference}`", path.display()));
    }
    Ok(())
}

fn violations<'a>(source: &str, forbidden: &[&'a str]) -> Vec<&'a str> {
    let code: Vec<&str> = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    forbidden
        .iter()
        .copied()
        .filter(|reference| code.iter().any(|line| line.contains(reference)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::violations;

    #[test]
    fn detecta_referencias_e_ignora_comentarios() {
        let source = "// rmcp::tool\nuse reqwest::Client;";
        assert_eq!(violations(source, &["rmcp::", "reqwest::"]), ["reqwest::"]);
    }
}
