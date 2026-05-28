//! Domaine de Forage : modèle de document parsé-en-canaux + normalisé, trait
//! `Detector`, détecteurs purs et `Engine` qui orchestre + retraduit les spans.
//!
//! Aucune dépendance d'infrastructure (pas de comrak, pas de tables Unicode).
//! Les algorithmes purs (`aho-corasick`) sont admis.

pub mod detector;
pub mod detectors;
pub mod doc;
pub mod engine;
pub mod error;
pub mod patterns;
pub mod span_map;

pub use detector::Detector;
pub use doc::{Channel, ChannelKind, NormalizedDoc};
pub use engine::Engine;
pub use error::DomainError;
pub use patterns::PatternSet;
pub use span_map::SpanMap;

pub use palisade_contract::{Category, Confidence, Finding, Severity, Span};
