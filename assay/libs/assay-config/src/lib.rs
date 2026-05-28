//! Config typée via `clap` + `dotenvy`.

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum RulesetSource {
    Embedded,
    File,
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Parser)]
#[command(
    name = "assay",
    about = "Scoring component for a prompt-injection guard"
)]
pub struct Config {
    #[arg(long, env = "ASSAY_RULESET_SOURCE", value_enum, default_value_t = RulesetSource::Embedded)]
    pub ruleset_source: RulesetSource,

    #[arg(long, env = "ASSAY_RULESET_PATH")]
    pub ruleset_path: Option<PathBuf>,

    #[arg(long, env = "ASSAY_INPUT")]
    pub input: Option<PathBuf>,

    #[arg(long, env = "ASSAY_FORMAT", value_enum, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,
}

/// Charge `.env` puis parse les arguments. À appeler tout au début de `main`.
pub fn load() -> Config {
    let _ = dotenvy::dotenv();
    Config::parse()
}
