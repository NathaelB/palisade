use crate::SpanMap;
use palisade_contract::Finding;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelKind {
    Prose,
    HtmlComment,
    CodeBlock,
    AltText,
    LinkTarget,
}

/// Tranche de texte normalisé portant un rôle structurel.
///
/// `text` est en coords du texte NORMALISÉ ; `base` est l'offset de début dans
/// le texte normalisé. Les détecteurs composent `base + position_locale`,
/// l'`Engine` retraduit vers l'original via le `SpanMap`.
#[derive(Debug, Clone)]
pub struct Channel {
    pub kind: ChannelKind,
    pub text: String,
    pub base: usize,
}

#[derive(Debug, Clone)]
pub struct NormalizedDoc {
    pub normalized_text: String,
    pub span_map: SpanMap,
    pub channels: Vec<Channel>,
    /// Findings produits par la passe de normalisation (contenu caché),
    /// déjà en coords ORIGINALES.
    pub pre_findings: Vec<Finding>,
}
