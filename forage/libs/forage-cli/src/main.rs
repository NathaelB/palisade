//! Binaire `forage` : composition root + I/O.

use forage_cli::{detect_text, CliError};
use forage_config::{Config, OutputFormat};
use palisade_contract::Finding;
use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cfg = forage_config::load();
    match run(cfg) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(cfg: Config) -> Result<(), CliError> {
    let raw = read_input(&cfg)?;
    let findings = detect_text(&cfg, &raw)?;
    match cfg.format {
        OutputFormat::Json => println!("{}", palisade_wire::render_findings(&findings)?),
        OutputFormat::Text => print!("{}", render_text(&findings, &raw)),
    }
    Ok(())
}

fn read_input(cfg: &Config) -> std::io::Result<String> {
    match &cfg.input {
        Some(path) => std::fs::read_to_string(path),
        None => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            Ok(s)
        }
    }
}

fn render_text(findings: &[Finding], raw: &str) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    let _ = writeln!(s, "findings: {}", findings.len());
    for f in findings {
        let snippet = raw
            .get(f.span.start..f.span.end)
            .map(|x| x.chars().take(60).collect::<String>())
            .unwrap_or_default();
        let _ = writeln!(
            s,
            "  - {:<18} {:<8} conf={:.2} [{}..{}] det={} :: {}",
            f.category.as_str(),
            f.severity.as_str(),
            f.confidence.value(),
            f.span.start,
            f.span.end,
            f.detector,
            snippet.replace('\n', "\\n"),
        );
    }
    s
}
