//! Adapter sortant : charge un ruleset depuis un fichier TOML.

use assay_domain::{ruleset::RulesetInput, Category, Ruleset, RulesetError, Severity};
use assay_ports::RulesetProvider;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FileRulesetError {
    #[error("io error reading {path:?}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("toml parse error in {path:?}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error(transparent)]
    Ruleset(#[from] RulesetError),
    #[error("unknown category: {0}")]
    UnknownCategory(String),
    #[error("unknown severity: {0}")]
    UnknownSeverity(String),
}

#[derive(Debug, Clone)]
pub struct FileRulesetProvider {
    path: PathBuf,
}

impl FileRulesetProvider {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct RawRuleset {
    version: String,
    category_weights: std::collections::BTreeMap<String, f32>,
    severity_intensity: std::collections::BTreeMap<String, f32>,
}

fn parse_category(s: &str) -> Result<Category, FileRulesetError> {
    match s {
        "HiddenContent" => Ok(Category::HiddenContent),
        "RoleInjection" => Ok(Category::RoleInjection),
        "Encoded" => Ok(Category::Encoded),
        "StructuralAnomaly" => Ok(Category::StructuralAnomaly),
        "Semantic" => Ok(Category::Semantic),
        other => Err(FileRulesetError::UnknownCategory(other.into())),
    }
}

fn parse_severity(s: &str) -> Result<Severity, FileRulesetError> {
    match s {
        "Low" => Ok(Severity::Low),
        "Medium" => Ok(Severity::Medium),
        "High" => Ok(Severity::High),
        "Critical" => Ok(Severity::Critical),
        other => Err(FileRulesetError::UnknownSeverity(other.into())),
    }
}

impl RulesetProvider for FileRulesetProvider {
    type Error = FileRulesetError;

    fn load(&self) -> Result<Ruleset, Self::Error> {
        let bytes = std::fs::read_to_string(&self.path).map_err(|e| FileRulesetError::Io {
            path: self.path.clone(),
            source: e,
        })?;
        let raw: RawRuleset = toml::from_str(&bytes).map_err(|e| FileRulesetError::Parse {
            path: self.path.clone(),
            source: e,
        })?;

        let mut category_weights = Vec::with_capacity(raw.category_weights.len());
        for (k, v) in raw.category_weights {
            category_weights.push((parse_category(&k)?, v));
        }
        let mut severity_intensity = Vec::with_capacity(raw.severity_intensity.len());
        for (k, v) in raw.severity_intensity {
            severity_intensity.push((parse_severity(&k)?, v));
        }

        Ok(Ruleset::new(RulesetInput {
            version: raw.version,
            category_weights,
            severity_intensity,
        })?)
    }
}
