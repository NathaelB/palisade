/// Confiance d'un détecteur dans son finding, contrainte à `[0.0, 1.0]`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Confidence(f32);

impl Confidence {
    /// Construit en clampant défensivement dans `[0,1]`. Les NaN sont mappés à 0.
    pub fn new(v: f32) -> Self {
        let clamped = if v.is_nan() {
            0.0
        } else if v < 0.0 {
            0.0
        } else if v > 1.0 {
            1.0
        } else {
            v
        };
        Confidence(clamped)
    }

    pub fn value(self) -> f32 {
        self.0
    }
}
