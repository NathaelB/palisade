use crate::{Channel, ChannelKind, Detector, NormalizedDoc, PatternSet};
use aho_corasick::AhoCorasick;
use palisade_contract::{Category, Confidence, Finding, Severity, Span};

/// Détecteur d'injection de rôle par matching littéral (case-insensitive ASCII).
pub struct PatternDetector {
    matcher: AhoCorasick,
}

impl PatternDetector {
    pub fn new(set: &PatternSet) -> Self {
        Self {
            matcher: set.build_matcher(),
        }
    }

    fn channel_eligible(c: &Channel) -> bool {
        matches!(
            c.kind,
            ChannelKind::Prose | ChannelKind::HtmlComment | ChannelKind::AltText
        )
    }
}

impl Detector for PatternDetector {
    fn id(&self) -> &'static str {
        "pattern"
    }

    fn scan(&self, doc: &NormalizedDoc) -> Vec<Finding> {
        let mut out = Vec::new();
        for ch in &doc.channels {
            if !Self::channel_eligible(ch) {
                continue;
            }
            for m in self.matcher.find_iter(&ch.text) {
                let start = ch.base + m.start();
                let end = ch.base + m.end();
                let evidence = redact(&ch.text[m.start()..m.end()]);
                out.push(Finding {
                    category: Category::RoleInjection,
                    severity: Severity::High,
                    confidence: Confidence::new(0.9),
                    span: Span { start, end },
                    evidence,
                    detector: "pattern".into(),
                });
            }
        }
        out
    }
}

fn redact(s: &str) -> String {
    let trimmed: String = s.chars().take(80).collect();
    trimmed
}
