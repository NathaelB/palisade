//! Ports synchrones (driving + driven) de l'hexagone.

use assay_domain::{Finding, Ruleset, ScoreBreakdown};
use core::fmt;

/// Port entrant : surface utilisable par les adapters de droite (CLI, HTTP…).
pub trait ScoreUseCase {
    type Error: std::error::Error + 'static;
    fn score(&self, findings: &[Finding]) -> Result<ScoreBreakdown, Self::Error>;
}

/// Port sortant : source du ruleset (embedded, fichier, base…).
pub trait RulesetProvider {
    type Error: std::error::Error + 'static;
    fn load(&self) -> Result<Ruleset, Self::Error>;
}

#[derive(Debug)]
pub struct BoxedError(pub Box<dyn std::error::Error + Send + Sync>);

impl fmt::Display for BoxedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for BoxedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }
}
