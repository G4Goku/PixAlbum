//! Photo adjustments on a frame: non-destructive, drawn by both renderers through
//! `assets/shaders/adjust.sksl`. The original and its previews are never changed.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::element::within;
use crate::error::Result;

/// Exposure in stops, either way.
pub const MAX_EXPOSURE: f64 = 2.0;
/// Contrast, warmth and saturation run from −100 to +100.
pub const MAX_AMOUNT: f64 = 100.0;

/// How a frame's photo is adjusted. All zero and colour is the photo as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Adjust {
    /// Stops (EV), −2 to +2.
    #[serde(default)]
    pub exposure: f64,
    /// −100 (flat) to +100 (punchy).
    #[serde(default)]
    pub contrast: f64,
    /// −100 (cool) to +100 (warm).
    #[serde(default)]
    pub warmth: f64,
    /// −100 (grey) to +100 (vivid).
    #[serde(default)]
    pub saturation: f64,
    /// Black and white.
    #[serde(default)]
    pub mono: bool,
}

impl Adjust {
    /// Draws the photo exactly as it is.
    pub fn is_neutral(&self) -> bool {
        self.exposure == 0.0
            && self.contrast == 0.0
            && self.warmth == 0.0
            && self.saturation == 0.0
            && !self.mono
    }

    /// Rejects values out of range or not finite.
    pub fn check(&self) -> Result<()> {
        within("Exposure", self.exposure, -MAX_EXPOSURE, MAX_EXPOSURE)?;
        within("Contrast", self.contrast, -MAX_AMOUNT, MAX_AMOUNT)?;
        within("Warmth", self.warmth, -MAX_AMOUNT, MAX_AMOUNT)?;
        within("Saturation", self.saturation, -MAX_AMOUNT, MAX_AMOUNT)
    }

    /// The shader's uniforms, in its order: exposure (EV), then contrast, warmth and
    /// saturation from −1 to 1 (black and white is saturation −1).
    pub fn uniforms(&self) -> [f32; 4] {
        let unit = |v: f64| (v / MAX_AMOUNT) as f32;
        let saturation = if self.mono {
            -1.0
        } else {
            unit(self.saturation)
        };
        [
            self.exposure as f32,
            unit(self.contrast),
            unit(self.warmth),
            saturation,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_and_ranges() {
        assert!(Adjust::default().is_neutral());
        let warm = Adjust {
            warmth: 20.0,
            ..Adjust::default()
        };
        assert!(!warm.is_neutral());
        assert!(warm.check().is_ok());
        let mono = Adjust {
            mono: true,
            saturation: 40.0,
            ..Adjust::default()
        };
        assert_eq!(mono.uniforms(), [0.0, 0.0, 0.0, -1.0]);
        for bad in [
            Adjust {
                exposure: 2.5,
                ..Adjust::default()
            },
            Adjust {
                contrast: f64::NAN,
                ..Adjust::default()
            },
            Adjust {
                saturation: -101.0,
                ..Adjust::default()
            },
        ] {
            assert!(bad.check().is_err(), "{bad:?}");
        }
    }
}
