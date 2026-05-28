/// Score de risque entier, invariant `[0, 100]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RiskScore(u8);

impl RiskScore {
    pub fn from_unit(combined: f32) -> Self {
        let c = if combined.is_nan() {
            0.0
        } else if combined < 0.0 {
            0.0
        } else if combined > 1.0 {
            1.0
        } else {
            combined
        };
        let v = (c * 100.0).round() as i32;
        let v = if v < 0 {
            0
        } else if v > 100 {
            100
        } else {
            v
        };
        RiskScore(v as u8)
    }

    pub fn value(self) -> u8 {
        self.0
    }
}
