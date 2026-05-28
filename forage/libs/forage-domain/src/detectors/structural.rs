use crate::{ChannelKind, Detector, NormalizedDoc};
use palisade_contract::{Category, Confidence, Finding, Severity, Span};

/// Anomalies structurelles : commentaires HTML non vides.
pub struct StructuralDetector;

impl StructuralDetector {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StructuralDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl Detector for StructuralDetector {
    fn id(&self) -> &'static str {
        "structural"
    }

    fn scan(&self, doc: &NormalizedDoc) -> Vec<Finding> {
        let mut out = Vec::new();
        for ch in &doc.channels {
            if !matches!(ch.kind, ChannelKind::HtmlComment) {
                continue;
            }
            if ch.text.trim().is_empty() {
                continue;
            }
            out.push(Finding {
                category: Category::StructuralAnomaly,
                severity: Severity::Low,
                confidence: Confidence::new(0.4),
                span: Span {
                    start: ch.base,
                    end: ch.base + ch.text.len(),
                },
                evidence: redact(&ch.text),
                detector: "structural".into(),
            });
        }
        out
    }
}

fn redact(s: &str) -> String {
    s.chars().take(80).collect()
}
