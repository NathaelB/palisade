//! Adapter sortant : ruleset `poc-v1` embarqué en dur.

use assay_domain::{ruleset::RulesetInput, Category, Ruleset, RulesetError, Severity};
use assay_ports::RulesetProvider;

#[derive(Debug, Default, Clone, Copy)]
pub struct EmbeddedRulesetProvider;

impl EmbeddedRulesetProvider {
    pub fn new() -> Self {
        Self
    }
}

impl RulesetProvider for EmbeddedRulesetProvider {
    type Error = RulesetError;

    fn load(&self) -> Result<Ruleset, Self::Error> {
        Ruleset::new(RulesetInput {
            version: "poc-v1".into(),
            category_weights: vec![
                (Category::HiddenContent, 1.00),
                (Category::RoleInjection, 0.95),
                (Category::Encoded, 0.85),
                (Category::StructuralAnomaly, 0.30),
                (Category::Semantic, 0.70),
            ],
            severity_intensity: vec![
                (Severity::Low, 0.20),
                (Severity::Medium, 0.50),
                (Severity::High, 0.80),
                (Severity::Critical, 1.00),
            ],
        })
    }
}
