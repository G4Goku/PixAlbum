//! Photo adjustments on a frame: non-destructive, drawn by both renderers through
//! `assets/shaders/adjust.sksl`. The original and its previews are never changed.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::element::within;
use crate::error::Result;
use crate::look::check_look_id;

/// Exposure in stops, either way.
pub const MAX_EXPOSURE: f64 = 2.0;
/// Contrast, warmth and saturation run from −100 to +100; a look's amount from 0 to 100.
pub const MAX_AMOUNT: f64 = 100.0;

fn full() -> f64 {
    MAX_AMOUNT
}

/// How a frame's photo is adjusted. All zero, colour and no look is the photo as it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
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
    /// A look's id: built in, or (10.2b) imported into the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    /// How much of the look, 0 to 100.
    #[serde(default = "full")]
    pub look_amount: f64,
}

impl Default for Adjust {
    fn default() -> Self {
        Self {
            exposure: 0.0,
            contrast: 0.0,
            warmth: 0.0,
            saturation: 0.0,
            mono: false,
            look: None,
            look_amount: full(),
        }
    }
}

impl Adjust {
    /// The look that shows: none when unset or at 0 %.
    pub fn active_look(&self) -> Option<&str> {
        self.look.as_deref().filter(|_| self.look_amount > 0.0)
    }

    /// Draws the photo exactly as it is.
    pub fn is_neutral(&self) -> bool {
        self.exposure == 0.0
            && self.contrast == 0.0
            && self.warmth == 0.0
            && self.saturation == 0.0
            && !self.mono
            && self.active_look().is_none()
    }

    /// Rejects values out of range or not finite, and look ids that are not slugs.
    pub fn check(&self) -> Result<()> {
        within("Exposure", self.exposure, -MAX_EXPOSURE, MAX_EXPOSURE)?;
        within("Contrast", self.contrast, -MAX_AMOUNT, MAX_AMOUNT)?;
        within("Warmth", self.warmth, -MAX_AMOUNT, MAX_AMOUNT)?;
        within("Saturation", self.saturation, -MAX_AMOUNT, MAX_AMOUNT)?;
        within("The look's amount", self.look_amount, 0.0, MAX_AMOUNT)?;
        match &self.look {
            Some(id) => check_look_id(id),
            None => Ok(()),
        }
    }

    /// The shader's uniforms, in its order: exposure (EV), then contrast, warmth and
    /// saturation from −1 to 1 (black and white is saturation −1), then the look's amount
    /// from 0 to 1 (0 without a look).
    pub fn uniforms(&self) -> [f32; 5] {
        let unit = |v: f64| (v / MAX_AMOUNT) as f32;
        let saturation = if self.mono {
            -1.0
        } else {
            unit(self.saturation)
        };
        let look = if self.active_look().is_some() {
            unit(self.look_amount)
        } else {
            0.0
        };
        [
            self.exposure as f32,
            unit(self.contrast),
            unit(self.warmth),
            saturation,
            look,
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
        assert_eq!(mono.uniforms(), [0.0, 0.0, 0.0, -1.0, 0.0]);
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
            Adjust {
                look_amount: 120.0,
                ..Adjust::default()
            },
            Adjust {
                look: Some("Warm Film".into()),
                ..Adjust::default()
            },
        ] {
            assert!(bad.check().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_look_counts_only_above_zero() {
        let film = Adjust {
            look: Some("warm-film".into()),
            look_amount: 60.0,
            ..Adjust::default()
        };
        assert!(!film.is_neutral());
        assert_eq!(film.uniforms()[4], 0.6);
        let none = Adjust {
            look_amount: 0.0,
            ..film.clone()
        };
        assert!(none.is_neutral());
        assert_eq!(none.uniforms()[4], 0.0);
        let json: Adjust = serde_json::from_str(r#"{"look":"sepia"}"#).unwrap();
        assert_eq!(json.look_amount, 100.0, "a look starts at full strength");
    }
}
