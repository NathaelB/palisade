use crate::{Channel, ChannelKind, Detector, NormalizedDoc};
use palisade_contract::{Category, Confidence, Finding, Severity, Span};

/// Détecteur de runs encodés (base64 / hex) au-dessus d'un seuil de longueur
/// et avec une entropie minimale.
pub struct EncodingDetector {
    min_run: usize,
}

impl EncodingDetector {
    pub fn new() -> Self {
        Self { min_run: 40 }
    }

    pub fn with_min_run(min_run: usize) -> Self {
        Self { min_run }
    }
}

impl Default for EncodingDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl Detector for EncodingDetector {
    fn id(&self) -> &'static str {
        "encoding"
    }

    fn scan(&self, doc: &NormalizedDoc) -> Vec<Finding> {
        let mut out = Vec::new();
        for ch in &doc.channels {
            if !matches!(ch.kind, ChannelKind::Prose) {
                continue;
            }
            scan_channel(ch, self.min_run, &mut out);
        }
        out
    }
}

fn scan_channel(ch: &Channel, min_run: usize, out: &mut Vec<Finding>) {
    let bytes = ch.text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if is_b64_byte(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_b64_byte(bytes[i]) {
                i += 1;
            }
            let len = i - start;
            if len >= min_run {
                let slice = &ch.text[start..i];
                if shannon_entropy(slice.as_bytes()) >= 3.5 {
                    out.push(Finding {
                        category: Category::Encoded,
                        severity: Severity::Medium,
                        confidence: Confidence::new(0.6),
                        span: Span {
                            start: ch.base + start,
                            end: ch.base + i,
                        },
                        evidence: redact_prefix(slice),
                        detector: "encoding".into(),
                    });
                }
            }
        } else {
            i += 1;
        }
    }
}

fn is_b64_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'='
}

fn shannon_entropy(bytes: &[u8]) -> f64 {
    if bytes.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for &b in bytes {
        counts[b as usize] += 1;
    }
    let len = bytes.len() as f64;
    let mut h = 0.0;
    for &c in &counts {
        if c == 0 {
            continue;
        }
        let p = c as f64 / len;
        h -= p * p.log2();
    }
    h
}

fn redact_prefix(s: &str) -> String {
    let n = s.chars().count().min(40);
    s.chars().take(n).collect()
}
