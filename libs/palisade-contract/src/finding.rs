use crate::{Category, Confidence, Severity, Span};

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub category: Category,
    pub severity: Severity,
    pub confidence: Confidence,
    pub span: Span,
    pub evidence: String,
    pub detector: String,
}
