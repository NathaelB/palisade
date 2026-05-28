//! Service applicatif : orchestre domaine + port sortant.

use assay_domain::{score, Finding, ScoreBreakdown};
use assay_ports::{RulesetProvider, ScoreUseCase};
use thiserror::Error;

pub struct ScoringService<P: RulesetProvider> {
    provider: P,
}

impl<P: RulesetProvider> ScoringService<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }
}

#[derive(Debug, Error)]
pub enum ScoringServiceError {
    #[error("failed to load ruleset: {0}")]
    RulesetLoad(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl<P: RulesetProvider> ScoreUseCase for ScoringService<P>
where
    P::Error: Send + Sync,
{
    type Error = ScoringServiceError;

    fn score(&self, findings: &[Finding]) -> Result<ScoreBreakdown, Self::Error> {
        let rs = self
            .provider
            .load()
            .map_err(|e| ScoringServiceError::RulesetLoad(Box::new(e)))?;
        Ok(score(findings, &rs))
    }
}
