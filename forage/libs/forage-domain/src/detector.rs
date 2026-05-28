use crate::NormalizedDoc;
use palisade_contract::Finding;

/// Détecteur : produit des findings à partir d'un document normalisé.
///
/// Synchrone, pur, déterministe. Les spans émis sont en coords NORMALISÉES :
/// l'`Engine` les retraduit en coords originales via le `SpanMap`.
pub trait Detector: Send + Sync {
    fn id(&self) -> &'static str;
    fn scan(&self, doc: &NormalizedDoc) -> Vec<Finding>;
}
