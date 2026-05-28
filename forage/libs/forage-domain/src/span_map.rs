use palisade_contract::Span;

/// Mapping NORMALISÉ -> ORIGINAL au niveau octet.
///
/// Construit par le `Normalizer` au fil des transformations (NFKC, suppression
/// zero-width, neutralisation bidi). C'est l'unique source de vérité pour
/// retraduire les spans des détecteurs vers le texte original.
///
/// Représentation : segments contigus (en coords normalisées) chacun lié à un
/// offset d'origine. `lookup(n)` = `original_start + (n - normalized_start)`.
#[derive(Debug, Clone, Default)]
pub struct SpanMap {
    segments: Vec<Segment>,
    original_len: usize,
}

#[derive(Debug, Clone, Copy)]
struct Segment {
    normalized_start: usize,
    normalized_end: usize,
    original_start: usize,
    original_end: usize,
}

impl SpanMap {
    pub fn new(original_len: usize) -> Self {
        Self {
            segments: Vec::new(),
            original_len,
        }
    }

    /// Ajoute un segment : `[normalized_start, normalized_end)` (coords sortantes)
    /// correspond à `[original_start, original_end)` (coords entrantes).
    pub fn push_segment(
        &mut self,
        normalized_start: usize,
        normalized_end: usize,
        original_start: usize,
        original_end: usize,
    ) {
        self.segments.push(Segment {
            normalized_start,
            normalized_end,
            original_start,
            original_end,
        });
    }

    pub fn original_len(&self) -> usize {
        self.original_len
    }

    /// Convertit un span en coords normalisées vers la plage couvrante minimale
    /// en coords originales.
    pub fn to_original(&self, normalized: Span) -> Span {
        if self.segments.is_empty() {
            return normalized;
        }
        let start = self.normalized_offset_to_original(normalized.start, false);
        let end = self.normalized_offset_to_original(normalized.end, true);
        Span {
            start: start.min(end),
            end: start.max(end),
        }
    }

    /// `is_end`: pour la borne de fin, un offset coïncidant avec la fin d'un
    /// segment doit retourner la fin de ce segment (pas le début du suivant).
    fn normalized_offset_to_original(&self, n: usize, is_end: bool) -> usize {
        for seg in &self.segments {
            if n >= seg.normalized_start && n < seg.normalized_end {
                let delta = n - seg.normalized_start;
                let mapped = seg.original_start + delta;
                return mapped.min(seg.original_end);
            }
            if is_end && n == seg.normalized_end {
                return seg.original_end;
            }
        }
        // Au-delà du dernier segment : pointer la fin de l'original.
        if let Some(last) = self.segments.last() {
            if n >= last.normalized_end {
                return last.original_end.min(self.original_len);
            }
        }
        n.min(self.original_len)
    }
}
