//! Lê artefatos nomeados e imprime o manifesto determinístico.

use std::env;
use std::fs;
use std::process::ExitCode;

use template_auy_release::{Artifact, manifest};

fn main() -> ExitCode {
    let mut artifacts = Vec::new();
    for path in env::args().skip(1) {
        let Ok(bytes) = fs::read(&path) else {
            eprintln!("falha ao ler {path}");
            return ExitCode::from(5);
        };
        let Some(name) = path.rsplit('/').next() else {
            eprintln!("nome inválido: {path}");
            return ExitCode::from(2);
        };
        artifacts.push(Artifact::new(name, bytes));
    }
    print!("{}", manifest(&artifacts));
    ExitCode::SUCCESS
}
