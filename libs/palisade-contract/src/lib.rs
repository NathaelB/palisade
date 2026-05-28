//! Contrat partagé entre Forage (détection) et Assay (scoring).
//!
//! Crate pure : aucune dépendance externe. Les types ici sont la forme
//! d'échange interne (en mémoire) entre les deux composants. La forme de fil
//! (JSON) vit dans `palisade-wire`.

mod category;
mod confidence;
mod finding;
mod severity;
mod span;

pub use category::Category;
pub use confidence::Confidence;
pub use finding::Finding;
pub use severity::Severity;
pub use span::Span;
