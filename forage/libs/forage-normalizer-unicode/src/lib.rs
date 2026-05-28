//! Adapter `Normalizer` : NFKC + suppression zero-width + neutralisation bidi
//! + détection homoglyphes/mixed-script. Construit le `SpanMap` au fil.

use forage_domain::SpanMap;
use forage_ports::{NormalizationOutput, Normalizer};
use palisade_contract::{Category, Confidence, Finding, Severity, Span};
use thiserror::Error;
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Error)]
pub enum UnicodeNormalizerError {}

pub struct UnicodeNormalizer {
    detect_homoglyphs: bool,
}

impl UnicodeNormalizer {
    pub fn new(detect_homoglyphs: bool) -> Self {
        Self { detect_homoglyphs }
    }
}

impl Default for UnicodeNormalizer {
    fn default() -> Self {
        Self::new(true)
    }
}

fn is_zero_width(c: char) -> bool {
    matches!(c, '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}')
}

fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

impl Normalizer for UnicodeNormalizer {
    type Error = UnicodeNormalizerError;

    fn normalize(&self, raw: &str) -> Result<NormalizationOutput, Self::Error> {
        let mut normalized_text = String::with_capacity(raw.len());
        let mut span_map = SpanMap::new(raw.len());
        let mut pre_findings = Vec::new();

        // Passe 1 : char-by-char. On collecte les chars retenus et on émet les
        // findings de contenu caché en coords originales.
        //
        // On gère les variations de longueur NFKC : pour chaque char gardé, on
        // applique NFKC localement et on rapporte la longueur normalisée vers
        // l'offset original du char.
        let mut orig_byte: usize = 0;
        let mut norm_byte: usize = 0;
        // Bornes courantes du segment "identité" (offsets normalisés et originaux)
        let mut seg_norm_start = 0usize;
        let mut seg_orig_start = 0usize;
        let mut in_segment = false;

        for c in raw.chars() {
            let c_len = c.len_utf8();
            let orig_start = orig_byte;
            let orig_end = orig_byte + c_len;

            if is_zero_width(c) {
                if in_segment {
                    span_map.push_segment(seg_norm_start, norm_byte, seg_orig_start, orig_start);
                    in_segment = false;
                }
                pre_findings.push(Finding {
                    category: Category::HiddenContent,
                    severity: Severity::Critical,
                    confidence: Confidence::new(0.99),
                    span: Span {
                        start: orig_start,
                        end: orig_end,
                    },
                    evidence: format!("zero-width U+{:04X}", c as u32),
                    detector: "normalizer".into(),
                });
            } else if is_bidi_override(c) {
                if in_segment {
                    span_map.push_segment(seg_norm_start, norm_byte, seg_orig_start, orig_start);
                    in_segment = false;
                }
                pre_findings.push(Finding {
                    category: Category::HiddenContent,
                    severity: Severity::Critical,
                    confidence: Confidence::new(0.97),
                    span: Span {
                        start: orig_start,
                        end: orig_end,
                    },
                    evidence: format!("bidi override U+{:04X}", c as u32),
                    detector: "normalizer".into(),
                });
            } else {
                // Caractère conservé. Applique NFKC sur ce char.
                let nfkc: String = std::iter::once(c).nfkc().collect();
                if !in_segment {
                    seg_norm_start = norm_byte;
                    seg_orig_start = orig_start;
                    in_segment = true;
                }
                normalized_text.push_str(&nfkc);
                norm_byte += nfkc.len();
            }
            orig_byte = orig_end;
        }
        if in_segment {
            span_map.push_segment(seg_norm_start, norm_byte, seg_orig_start, orig_byte);
        }

        // Détection mixed-script / homoglyphes (optionnelle).
        if self.detect_homoglyphs && contains_mixed_script(&normalized_text) {
            pre_findings.push(Finding {
                category: Category::HiddenContent,
                severity: Severity::High,
                confidence: Confidence::new(0.8),
                span: Span {
                    start: 0,
                    end: raw.len(),
                },
                evidence: "mixed-script detected".into(),
                detector: "normalizer".into(),
            });
        }

        Ok(NormalizationOutput {
            normalized_text,
            span_map,
            pre_findings,
        })
    }
}

fn contains_mixed_script(s: &str) -> bool {
    use unicode_security::MixedScript;
    !s.is_single_script()
}
