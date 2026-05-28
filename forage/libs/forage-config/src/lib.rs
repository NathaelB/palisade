//! Config typée via `clap` + `dotenvy`.

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Text,
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum OnOff {
    On,
    Off,
}

impl OnOff {
    pub fn enabled(self) -> bool {
        matches!(self, OnOff::On)
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "forage",
    about = "Detection component for a prompt-injection guard"
)]
pub struct Config {
    #[arg(long, env = "FORAGE_INPUT")]
    pub input: Option<PathBuf>,

    #[arg(long, env = "FORAGE_FORMAT", value_enum, default_value_t = OutputFormat::Json)]
    pub format: OutputFormat,

    /// Liste d'`id` séparés par `,`. Vide ⇒ tous les détecteurs activés.
    #[arg(long, env = "FORAGE_DETECTORS")]
    pub detectors: Option<String>,

    #[arg(long, env = "FORAGE_HOMOGLYPHS", value_enum, default_value_t = OnOff::On)]
    pub homoglyphs: OnOff,

    /// `embedded` (défaut) ou chemin de fichier (un pattern par ligne).
    #[arg(long, env = "FORAGE_PATTERNS", default_value = "embedded")]
    pub patterns: String,
}

impl Config {
    pub fn detector_filter(&self) -> Option<Vec<String>> {
        self.detectors.as_ref().map(|s| {
            s.split(',')
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect()
        })
    }
}

pub fn load() -> Config {
    let _ = dotenvy::dotenv();
    Config::parse()
}
