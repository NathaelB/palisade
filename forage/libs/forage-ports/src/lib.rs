//! Ports de Forage (synchrones, sans `async-trait`).
//!
//! Sortants : `Normalizer`, `DocumentParser`. Entrant : `DetectUseCase`.

use forage_domain::{Channel, NormalizedDoc, SpanMap};
use palisade_contract::Finding;

/// Sortie de la passe de normalisation.
pub struct NormalizationOutput {
    pub normalized_text: String,
    pub span_map: SpanMap,
    /// Findings de contenu caché (zero-width, bidi, homoglyphes), en coords
    /// ORIGINALES.
    pub pre_findings: Vec<Finding>,
}

/// Port sortant : convertit un texte brut en texte normalisé + mapping +
/// findings de contenu caché.
pub trait Normalizer {
    type Error: std::error::Error + Send + Sync + 'static;
    fn normalize(&self, raw: &str) -> Result<NormalizationOutput, Self::Error>;
}

/// Port sortant : découpe un texte normalisé en canaux structurels.
pub trait DocumentParser {
    type Error: std::error::Error + Send + Sync + 'static;
    fn parse(&self, normalized_text: &str) -> Result<Vec<Channel>, Self::Error>;
}

/// Port entrant : pipeline complet `&str -> Vec<Finding>`.
pub trait DetectUseCase {
    type Error: std::error::Error + Send + Sync + 'static;
    fn detect(&self, raw: &str) -> Result<Vec<Finding>, Self::Error>;
}

/// Helper : assemble un `NormalizedDoc` à partir de la sortie du Normalizer
/// et du Parser.
pub fn assemble(out: NormalizationOutput, channels: Vec<Channel>) -> NormalizedDoc {
    NormalizedDoc {
        normalized_text: out.normalized_text,
        span_map: out.span_map,
        channels,
        pre_findings: out.pre_findings,
    }
}
