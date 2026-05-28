use crate::{Category, Finding, RiskScore, Ruleset};

#[derive(Debug, Clone)]
pub struct CategoryAggregate {
    pub category: Category,
    pub count: usize,
    pub peak_intensity: f32,
    pub contribution: f32,
}

#[derive(Debug, Clone)]
pub struct ScoreBreakdown {
    pub aggregates: Vec<CategoryAggregate>,
    pub combined: f32,
    pub score: RiskScore,
}

/// Score = f(findings, ruleset). Fonction pure, totale, sans panic.
///
/// Trois étages :
/// 1. Agrégation par MAX d'intensité par catégorie → anti-dilution.
/// 2. Pondération par poids de catégorie (issu du ruleset).
/// 3. Combinaison noisy-OR : `1 - Π (1 - contrib_c)`. Sature vers 1.0, rendement
///    marginal décroissant → anti-flooding.
pub fn score(findings: &[Finding], ruleset: &Ruleset) -> ScoreBreakdown {
    let mut peaks: [(usize, f32); 5] = [(0, 0.0); 5];

    for f in findings {
        let intensity = ruleset.intensity(f.severity) * f.confidence.value();
        let idx = cat_idx(f.category);
        peaks[idx].0 += 1;
        if intensity > peaks[idx].1 {
            peaks[idx].1 = intensity;
        }
    }

    let mut aggregates: Vec<CategoryAggregate> = Vec::with_capacity(5);
    for (i, cat) in Category::ALL.iter().enumerate() {
        let (count, peak) = peaks[i];
        if count == 0 {
            continue;
        }
        let contribution = clamp01(ruleset.weight(*cat) * peak);
        aggregates.push(CategoryAggregate {
            category: *cat,
            count,
            peak_intensity: peak,
            contribution,
        });
    }

    // Produit vide (aucune catégorie) → 1 → combined = 0 → score = 0.
    let mut prod = 1.0_f32;
    for a in &aggregates {
        prod *= 1.0 - a.contribution;
    }
    let combined = clamp01(1.0 - prod);

    aggregates.sort_by(|a, b| {
        b.contribution
            .partial_cmp(&a.contribution)
            .unwrap_or(core::cmp::Ordering::Equal)
    });

    ScoreBreakdown {
        aggregates,
        combined,
        score: RiskScore::from_unit(combined),
    }
}

fn clamp01(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else if v < 0.0 {
        0.0
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

fn cat_idx(c: Category) -> usize {
    match c {
        Category::HiddenContent => 0,
        Category::RoleInjection => 1,
        Category::Encoded => 2,
        Category::StructuralAnomaly => 3,
        Category::Semantic => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ruleset::RulesetInput;
    use crate::{Confidence, Severity, Span};

    fn poc_ruleset() -> Ruleset {
        Ruleset::new(RulesetInput {
            version: "poc-v1".into(),
            category_weights: vec![
                (Category::HiddenContent, 1.0),
                (Category::RoleInjection, 0.95),
                (Category::Encoded, 0.85),
                (Category::StructuralAnomaly, 0.30),
                (Category::Semantic, 0.70),
            ],
            severity_intensity: vec![
                (Severity::Low, 0.20),
                (Severity::Medium, 0.50),
                (Severity::High, 0.80),
                (Severity::Critical, 1.00),
            ],
        })
        .expect("valid")
    }

    fn mk(cat: Category, sev: Severity, conf: f32) -> Finding {
        Finding {
            category: cat,
            severity: sev,
            confidence: Confidence::new(conf),
            span: Span { start: 0, end: 0 },
            evidence: String::new(),
            detector: "test".into(),
        }
    }

    #[test]
    fn clean_doc_is_low() {
        let rs = poc_ruleset();
        let empty = score(&[], &rs);
        assert_eq!(empty.score.value(), 0);

        let only_low = vec![
            mk(Category::StructuralAnomaly, Severity::Low, 0.5),
            mk(Category::StructuralAnomaly, Severity::Low, 0.4),
        ];
        let s = score(&only_low, &rs);
        assert!(s.score.value() < 20, "got {}", s.score.value());
    }

    #[test]
    fn isolated_critical_is_high() {
        let rs = poc_ruleset();
        let findings = vec![mk(Category::HiddenContent, Severity::Critical, 1.0)];
        let s = score(&findings, &rs);
        assert!(s.score.value() >= 90, "got {}", s.score.value());
    }

    #[test]
    fn anti_dilution_preserves_critical() {
        let rs = poc_ruleset();
        let baseline = score(&[mk(Category::HiddenContent, Severity::Critical, 1.0)], &rs);

        let mut mixed = vec![mk(Category::HiddenContent, Severity::Critical, 1.0)];
        for _ in 0..50 {
            mixed.push(mk(Category::StructuralAnomaly, Severity::Low, 0.5));
        }
        let s = score(&mixed, &rs);

        assert!(s.score.value() >= 90, "got {}", s.score.value());
        // L'écart doit rester modeste : la dilution n'écrase pas le critical.
        let diff = (s.score.value() as i32 - baseline.score.value() as i32).abs();
        assert!(diff <= 5, "diff was {}", diff);
    }

    #[test]
    fn anti_flooding_bounds_low_only() {
        let rs = poc_ruleset();
        let mut flood = Vec::new();
        for _ in 0..100 {
            flood.push(mk(Category::StructuralAnomaly, Severity::Low, 1.0));
        }
        let s = score(&flood, &rs);
        // peak=0.20, weight=0.30 → contribution=0.06, combined=0.06, score≈6.
        assert!(s.score.value() < 50, "got {}", s.score.value());
    }

    #[test]
    fn determinism() {
        let rs = poc_ruleset();
        let f = vec![
            mk(Category::HiddenContent, Severity::Critical, 1.0),
            mk(Category::RoleInjection, Severity::High, 0.9),
            mk(Category::StructuralAnomaly, Severity::Low, 0.2),
        ];
        let a = score(&f, &rs);
        let b = score(&f, &rs);
        assert_eq!(a.score.value(), b.score.value());
        assert_eq!(a.combined.to_bits(), b.combined.to_bits());
    }

    #[test]
    fn invalid_ruleset_missing_category() {
        let r = Ruleset::new(RulesetInput {
            version: "broken".into(),
            category_weights: vec![
                (Category::HiddenContent, 1.0),
                (Category::RoleInjection, 0.9),
                (Category::Encoded, 0.8),
                (Category::StructuralAnomaly, 0.3),
                // Semantic manquant
            ],
            severity_intensity: vec![
                (Severity::Low, 0.2),
                (Severity::Medium, 0.5),
                (Severity::High, 0.8),
                (Severity::Critical, 1.0),
            ],
        });
        assert!(matches!(
            r,
            Err(crate::RulesetError::MissingCategoryWeight(
                Category::Semantic
            ))
        ));
    }
}
