use crate::{Category, Severity};
use core::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum RulesetError {
    MissingCategoryWeight(Category),
    MissingSeverityIntensity(Severity),
    WeightOutOfRange { category: Category, value: f32 },
    IntensityOutOfRange { severity: Severity, value: f32 },
}

impl fmt::Display for RulesetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RulesetError::MissingCategoryWeight(c) => {
                write!(f, "missing category weight for {}", c.as_str())
            }
            RulesetError::MissingSeverityIntensity(s) => {
                write!(f, "missing severity intensity for {}", s.as_str())
            }
            RulesetError::WeightOutOfRange { category, value } => write!(
                f,
                "weight for {} out of range [0,1]: {}",
                category.as_str(),
                value
            ),
            RulesetError::IntensityOutOfRange { severity, value } => write!(
                f,
                "intensity for {} out of range [0,1]: {}",
                severity.as_str(),
                value
            ),
        }
    }
}

impl std::error::Error for RulesetError {}

#[derive(Debug, Clone, PartialEq)]
pub enum ScoreError {}

impl fmt::Display for ScoreError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl std::error::Error for ScoreError {}
