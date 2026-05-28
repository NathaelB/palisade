use crate::{Detector, NormalizedDoc};
use palisade_contract::{Finding, Span};

/// Orchestrateur synchrone : exécute les détecteurs, retraduit les spans vers
/// les coords originales, fusionne avec les `pre_findings` du Normalizer,
/// trie de façon stable et déterministe.
pub struct Engine {
    detectors: Vec<Box<dyn Detector>>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            detectors: Vec::new(),
        }
    }

    pub fn with(mut self, d: Box<dyn Detector>) -> Self {
        self.detectors.push(d);
        self
    }

    pub fn register(&mut self, d: Box<dyn Detector>) {
        self.detectors.push(d);
    }

    pub fn run(&self, doc: &NormalizedDoc) -> Vec<Finding> {
        let mut findings: Vec<Finding> = doc.pre_findings.clone();
        for det in &self.detectors {
            for mut f in det.scan(doc) {
                let original: Span = doc.span_map.to_original(f.span);
                f.span = original;
                findings.push(f);
            }
        }
        findings.sort_by(|a, b| {
            a.span
                .start
                .cmp(&b.span.start)
                .then(a.category.cmp(&b.category))
                .then(a.detector.cmp(&b.detector))
                .then(a.span.end.cmp(&b.span.end))
        });
        findings
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
