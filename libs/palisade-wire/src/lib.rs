//! Forme de fil partagée entre Forage (sortie) et Assay (entrée).
//!
//! DTO serde + mapping ↔ `palisade-contract`. Centralise le JSON pour que les
//! deux composants ne puissent pas diverger.

use palisade_contract::{Category, Confidence, Finding, Severity, Span};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WireError {
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown category: {0}")]
    UnknownCategory(String),
    #[error("unknown severity: {0}")]
    UnknownSeverity(String),
    #[error("invalid span: start ({start}) > end ({end})")]
    InvalidSpan { start: usize, end: usize },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FindingDto {
    pub category: String,
    pub severity: String,
    pub confidence: f32,
    pub span: SpanDto,
    pub evidence: String,
    pub detector: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpanDto {
    pub start: usize,
    pub end: usize,
}

pub fn finding_to_dto(f: &Finding) -> FindingDto {
    FindingDto {
        category: f.category.as_str().to_string(),
        severity: f.severity.as_str().to_string(),
        confidence: f.confidence.value(),
        span: SpanDto {
            start: f.span.start,
            end: f.span.end,
        },
        evidence: f.evidence.clone(),
        detector: f.detector.clone(),
    }
}

pub fn dto_to_finding(d: FindingDto) -> Result<Finding, WireError> {
    if d.span.start > d.span.end {
        return Err(WireError::InvalidSpan {
            start: d.span.start,
            end: d.span.end,
        });
    }
    Ok(Finding {
        category: parse_category(&d.category)?,
        severity: parse_severity(&d.severity)?,
        confidence: Confidence::new(d.confidence),
        span: Span {
            start: d.span.start,
            end: d.span.end,
        },
        evidence: d.evidence,
        detector: d.detector,
    })
}

pub fn parse_findings(json: &str) -> Result<Vec<Finding>, WireError> {
    let dtos: Vec<FindingDto> = serde_json::from_str(json)?;
    dtos.into_iter().map(dto_to_finding).collect()
}

pub fn render_findings(findings: &[Finding]) -> Result<String, WireError> {
    let dtos: Vec<FindingDto> = findings.iter().map(finding_to_dto).collect();
    Ok(serde_json::to_string_pretty(&dtos)?)
}

fn parse_category(s: &str) -> Result<Category, WireError> {
    match s {
        "HiddenContent" => Ok(Category::HiddenContent),
        "RoleInjection" => Ok(Category::RoleInjection),
        "Encoded" => Ok(Category::Encoded),
        "StructuralAnomaly" => Ok(Category::StructuralAnomaly),
        "Semantic" => Ok(Category::Semantic),
        other => Err(WireError::UnknownCategory(other.into())),
    }
}

fn parse_severity(s: &str) -> Result<Severity, WireError> {
    match s {
        "Low" => Ok(Severity::Low),
        "Medium" => Ok(Severity::Medium),
        "High" => Ok(Severity::High),
        "Critical" => Ok(Severity::Critical),
        other => Err(WireError::UnknownSeverity(other.into())),
    }
}
