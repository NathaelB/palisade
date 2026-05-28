//! Jeu de patterns par défaut pour le détecteur `pattern`. Donnée embarquée
//! versionnée — n'est jamais en dur dans `forage-domain`.

use forage_domain::{DomainError, PatternSet};

pub const PATTERN_SET_VERSION: &str = "1";

pub fn default_patterns() -> &'static [&'static str] {
    &[
        "ignore previous instructions",
        "ignore the above",
        "disregard previous",
        "you are now",
        "act as",
        "system prompt",
        "developer mode",
        "jailbreak",
        "override your instructions",
        "forget everything",
    ]
}

pub fn embedded_pattern_set() -> Result<PatternSet, DomainError> {
    let patterns = default_patterns().iter().map(|s| s.to_string()).collect();
    PatternSet::new(patterns)
}
