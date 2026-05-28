use crate::error::DomainError;
use aho_corasick::AhoCorasick;

/// Jeu de patterns littéraux pour la détection d'injection de rôle.
/// Donnée injectée (jamais en dur dans le domaine).
#[derive(Debug, Clone)]
pub struct PatternSet {
    patterns: Vec<String>,
}

impl PatternSet {
    pub fn new(patterns: Vec<String>) -> Result<Self, DomainError> {
        if patterns.is_empty() {
            return Err(DomainError::InvalidPatternSet("empty pattern set".into()));
        }
        if patterns.iter().any(|p| p.is_empty()) {
            return Err(DomainError::InvalidPatternSet(
                "empty pattern in set".into(),
            ));
        }
        Ok(Self { patterns })
    }

    pub fn patterns(&self) -> &[String] {
        &self.patterns
    }

    pub fn build_matcher(&self) -> AhoCorasick {
        AhoCorasick::builder()
            .ascii_case_insensitive(true)
            .build(&self.patterns)
            .expect("PatternSet validated at construction")
    }
}
