//! Frontière de sérialisation Assay : input via `palisade-wire`, output
//! `ScoreBreakdown` (spécifique à Assay).

use assay_domain::{CategoryAggregate, Finding, ScoreBreakdown};
pub use palisade_wire::WireError as IoError;
use serde::Serialize;

pub fn parse_findings(json: &str) -> Result<Vec<Finding>, IoError> {
    palisade_wire::parse_findings(json)
}

#[derive(Debug, Serialize)]
struct CategoryAggregateOut {
    category: &'static str,
    count: usize,
    peak_intensity: f32,
    contribution: f32,
}

#[derive(Debug, Serialize)]
struct ScoreBreakdownOut {
    score: u8,
    combined: f32,
    aggregates: Vec<CategoryAggregateOut>,
}

pub fn render_breakdown_json(b: &ScoreBreakdown) -> Result<String, IoError> {
    let out = ScoreBreakdownOut {
        score: b.score.value(),
        combined: b.combined,
        aggregates: b.aggregates.iter().map(map_aggregate).collect(),
    };
    Ok(serde_json::to_string_pretty(&out)?)
}

fn map_aggregate(a: &CategoryAggregate) -> CategoryAggregateOut {
    CategoryAggregateOut {
        category: a.category.as_str(),
        count: a.count,
        peak_intensity: a.peak_intensity,
        contribution: a.contribution,
    }
}

pub fn render_breakdown_text(b: &ScoreBreakdown) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    let _ = writeln!(s, "score: {} (combined={:.4})", b.score.value(), b.combined);
    let _ = writeln!(s, "aggregates:");
    for a in &b.aggregates {
        let _ = writeln!(
            s,
            "  - {:<18} count={:<4} peak={:.3} contribution={:.3}",
            a.category.as_str(),
            a.count,
            a.peak_intensity,
            a.contribution
        );
    }
    s
}
