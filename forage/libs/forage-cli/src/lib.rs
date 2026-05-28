//! Composition root réutilisable : assemble la `DetectionService` à partir de
//! la `Config` et expose `detect_text` pour les tests d'intégration.

use forage_application::{DetectionError, DetectionService};
use forage_config::{Config, OnOff};
use forage_domain::{
    detectors::{EncodingDetector, PatternDetector, StructuralDetector},
    Detector, DomainError, Engine, PatternSet,
};
use forage_normalizer_unicode::UnicodeNormalizer;
use forage_parser_markdown::MarkdownParser;
use forage_patterns_embedded::embedded_pattern_set;
use forage_ports::DetectUseCase;
use palisade_contract::Finding;
use std::collections::HashSet;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid pattern set: {0}")]
    Domain(#[from] DomainError),
    #[error("detection failed: {0}")]
    Detection(#[from] DetectionError),
    #[error("wire: {0}")]
    Wire(#[from] palisade_wire::WireError),
}

pub fn build_service(
    cfg: &Config,
) -> Result<DetectionService<UnicodeNormalizer, MarkdownParser>, CliError> {
    let normalizer = UnicodeNormalizer::new(matches!(cfg.homoglyphs, OnOff::On));
    let parser = MarkdownParser::new();
    let pattern_set = load_pattern_set(&cfg.patterns)?;

    let filter: Option<HashSet<String>> = cfg.detector_filter().map(|v| v.into_iter().collect());
    let enabled = |id: &str| filter.as_ref().map_or(true, |f| f.contains(id));

    let mut engine = Engine::new();
    if enabled("pattern") {
        engine.register(Box::new(PatternDetector::new(&pattern_set)) as Box<dyn Detector>);
    }
    if enabled("encoding") {
        engine.register(Box::new(EncodingDetector::new()));
    }
    if enabled("structural") {
        engine.register(Box::new(StructuralDetector::new()));
    }

    Ok(DetectionService::new(normalizer, parser, engine))
}

fn load_pattern_set(source: &str) -> Result<PatternSet, CliError> {
    if source == "embedded" {
        Ok(embedded_pattern_set()?)
    } else {
        let content = std::fs::read_to_string(Path::new(source))?;
        let patterns: Vec<String> = content
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        Ok(PatternSet::new(patterns)?)
    }
}

pub fn detect_text(cfg: &Config, raw: &str) -> Result<Vec<Finding>, CliError> {
    let svc = build_service(cfg)?;
    Ok(svc.detect(raw)?)
}
