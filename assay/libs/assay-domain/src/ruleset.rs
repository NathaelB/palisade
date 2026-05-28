use crate::{Category, RulesetError, Severity};

#[derive(Debug, Clone)]
pub struct Ruleset {
    version: String,
    category_weights: [(Category, f32); 5],
    severity_intensity: [(Severity, f32); 4],
}

/// Données brutes pour construire un `Ruleset` — validées par `Ruleset::new`.
pub struct RulesetInput {
    pub version: String,
    pub category_weights: Vec<(Category, f32)>,
    pub severity_intensity: Vec<(Severity, f32)>,
}

impl Ruleset {
    pub fn new(input: RulesetInput) -> Result<Self, RulesetError> {
        let mut weights: [Option<f32>; 5] = [None; 5];
        for (cat, w) in &input.category_weights {
            if !(0.0..=1.0).contains(w) || w.is_nan() {
                return Err(RulesetError::WeightOutOfRange {
                    category: *cat,
                    value: *w,
                });
            }
            weights[Self::cat_idx(*cat)] = Some(*w);
        }
        let mut intensities: [Option<f32>; 4] = [None; 4];
        for (sev, v) in &input.severity_intensity {
            if !(0.0..=1.0).contains(v) || v.is_nan() {
                return Err(RulesetError::IntensityOutOfRange {
                    severity: *sev,
                    value: *v,
                });
            }
            intensities[Self::sev_idx(*sev)] = Some(*v);
        }

        let mut cw = [(Category::HiddenContent, 0.0_f32); 5];
        for (i, cat) in Category::ALL.iter().enumerate() {
            match weights[i] {
                Some(w) => cw[i] = (*cat, w),
                None => return Err(RulesetError::MissingCategoryWeight(*cat)),
            }
        }
        let mut si = [(Severity::Low, 0.0_f32); 4];
        for (i, sev) in Severity::ALL.iter().enumerate() {
            match intensities[i] {
                Some(v) => si[i] = (*sev, v),
                None => return Err(RulesetError::MissingSeverityIntensity(*sev)),
            }
        }

        Ok(Ruleset {
            version: input.version,
            category_weights: cw,
            severity_intensity: si,
        })
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn weight(&self, c: Category) -> f32 {
        self.category_weights[Self::cat_idx(c)].1
    }

    pub fn intensity(&self, s: Severity) -> f32 {
        self.severity_intensity[Self::sev_idx(s)].1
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

    fn sev_idx(s: Severity) -> usize {
        match s {
            Severity::Low => 0,
            Severity::Medium => 1,
            Severity::High => 2,
            Severity::Critical => 3,
        }
    }
}
