//! Cœur de l'hexagone Assay : scoring et ruleset.
//!
//! Les types de contrat partagé (`Finding`, `Category`, `Severity`,
//! `Confidence`, `Span`) vivent dans `palisade-contract` et sont réexportés ici
//! pour les consommateurs internes d'Assay.

pub mod error;
pub mod risk;
pub mod ruleset;
pub mod scoring;

pub use palisade_contract::{Category, Confidence, Finding, Severity, Span};

pub use error::{RulesetError, ScoreError};
pub use risk::RiskScore;
pub use ruleset::Ruleset;
pub use scoring::{score, CategoryAggregate, ScoreBreakdown};
