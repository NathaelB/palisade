//! Composition root : câble config → provider → application → sortie.

use assay_application::ScoringService;
use assay_config::{Config, OutputFormat, RulesetSource};
use assay_io::{parse_findings, render_breakdown_json, render_breakdown_text};
use assay_ports::ScoreUseCase;
use assay_ruleset_embedded::EmbeddedRulesetProvider;
use assay_ruleset_file::FileRulesetProvider;
use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cfg = assay_config::load();
    match run(cfg) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

fn run(cfg: Config) -> Result<(), Box<dyn std::error::Error>> {
    let input = read_findings_json(&cfg)?;
    let findings = parse_findings(&input)?;

    let breakdown = match cfg.ruleset_source {
        RulesetSource::Embedded => {
            let svc = ScoringService::new(EmbeddedRulesetProvider::new());
            svc.score(&findings)?
        }
        RulesetSource::File => {
            let path = cfg
                .ruleset_path
                .as_ref()
                .ok_or("ASSAY_RULESET_PATH / --ruleset-path required when source=file")?;
            let svc = ScoringService::new(FileRulesetProvider::new(path));
            svc.score(&findings)?
        }
    };

    match cfg.format {
        OutputFormat::Text => print!("{}", render_breakdown_text(&breakdown)),
        OutputFormat::Json => println!("{}", render_breakdown_json(&breakdown)?),
    }
    Ok(())
}

fn read_findings_json(cfg: &Config) -> std::io::Result<String> {
    match &cfg.input {
        Some(path) => std::fs::read_to_string(path),
        None => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            Ok(s)
        }
    }
}
