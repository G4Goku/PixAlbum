//! Judging photos against their shoot: which look soft, dark, bright or noisy, and a keep score.
//! Sharpness and noise are judged against the shoot's own middle, since cameras, lenses and
//! subjects differ; exposure against fixed limits. Suggestions only: nothing is marked here.

use crate::analysis::Metrics;

/// Issue bits.
pub const SOFT: u8 = 1;
pub const DARK: u8 = 2;
pub const BRIGHT: u8 = 4;
pub const NOISY: u8 = 8;
/// An extra shot of a burst or a near-duplicate (set where shots are grouped, not here).
pub const DUP: u8 = 16;

/// Soft: acuity below this share of the shoot's median, or below the floor.
pub const SOFT_SHARE: f32 = 0.35;
pub const SOFT_FLOOR: f32 = 0.06;
/// Dark: the highlights (95th percentile) this low, the mean this low, or this share of the
/// pixels crushed to black. A night scene keeps its lights bright, so it is not dark.
pub const DARK_HIGHLIGHTS: f32 = 0.48;
pub const DARK_LUMA: f32 = 0.12;
pub const DARK_CLIP: f32 = 0.4;
/// Bright: this share of the pixels blown; highlights at the top with the shadows lifted this
/// far; or the mean above this.
pub const BRIGHT_CLIP: f32 = 0.05;
pub const BRIGHT_TOP: f32 = 0.98;
pub const BRIGHT_SHADOWS: f32 = 0.2;
pub const BRIGHT_LUMA: f32 = 0.77;
/// Noisy: noise above this many times the shoot's median and above the floor (0–255 scale).
pub const NOISY_TIMES: f32 = 2.0;
pub const NOISY_FLOOR: f32 = 5.0;
/// Photos whose hashes differ in this many bits or fewer look alike (a burst, a reframing).
pub const NEAR_HASH: u32 = 12;

/// The middle of a shoot, against which its photos are judged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shoot {
    pub acuity: f32,
    pub noise: f32,
}

/// A photo's verdict: issue bits and a keep score, 0–100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    pub issues: u8,
    pub score: u8,
}

impl Shoot {
    /// The medians of a shoot's measures. A shoot of one photo is judged against itself.
    pub fn new(all: &[Metrics]) -> Self {
        Shoot {
            acuity: median(all.iter().map(|m| m.acuity)),
            noise: median(all.iter().map(|m| m.noise)),
        }
    }

    pub fn judge(&self, m: &Metrics) -> Verdict {
        let mut issues = 0;
        if m.acuity < SOFT_FLOOR.max(SOFT_SHARE * self.acuity) {
            issues |= SOFT;
        }
        if m.highlights < DARK_HIGHLIGHTS || m.luma < DARK_LUMA || m.clip_low > DARK_CLIP {
            issues |= DARK;
        }
        if m.clip_high > BRIGHT_CLIP
            || (m.highlights >= BRIGHT_TOP && m.shadows > BRIGHT_SHADOWS)
            || m.luma > BRIGHT_LUMA
        {
            issues |= BRIGHT;
        }
        if m.noise > NOISY_FLOOR.max(NOISY_TIMES * self.noise) {
            issues |= NOISY;
        }
        Verdict {
            issues,
            score: self.score(m, issues),
        }
    }

    /// Sharpness counts most, then exposure, then noise; each part is 0–1.
    fn score(&self, m: &Metrics, issues: u8) -> u8 {
        let sharp = if self.acuity > 0.0 {
            (m.acuity / self.acuity).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let exposure = 1.0
            - (2.0 * (m.luma - 0.5).abs()).powi(2).min(1.0) * 0.6
            - (m.clip_high * 2.0).min(1.0) * 0.4
            - (m.clip_low * 1.5).min(1.0) * 0.3;
        let noise = if m.noise <= NOISY_FLOOR {
            1.0
        } else {
            (NOISY_FLOOR / m.noise).clamp(0.0, 1.0)
        };
        let mut score = 100.0 * (0.6 * sharp + 0.25 * exposure.max(0.0) + 0.15 * noise);
        // A photo with an issue never outranks a clean one by much.
        if issues & (SOFT | DARK | BRIGHT) != 0 {
            score = score.min(45.0);
        }
        score.round().clamp(0.0, 100.0) as u8
    }
}

fn median(values: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = values.filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        v[mid]
    } else {
        (v[mid - 1] + v[mid]) / 2.0
    }
}

/// Plain words for issue bits, for tooltips, the info panel and MCP.
pub fn reasons(issues: u8) -> Vec<&'static str> {
    [
        (SOFT, "soft focus"),
        (DARK, "too dark"),
        (BRIGHT, "too bright"),
        (NOISY, "noisy"),
        (DUP, "near-duplicate"),
    ]
    .into_iter()
    .filter(|(bit, _)| issues & bit != 0)
    .map(|(_, word)| word)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(acuity: f32, luma: f32, noise: f32) -> Metrics {
        Metrics {
            sharp: 100.0,
            acuity,
            luma,
            shadows: luma * 0.4,
            highlights: (luma * 1.6).min(0.97),
            clip_high: 0.0,
            clip_low: 0.0,
            noise,
            hash: 0,
        }
    }

    #[test]
    fn judges_against_the_shoot() {
        let shoot = Shoot::new(&[m(1.0, 0.5, 2.0), m(1.2, 0.5, 2.0), m(0.9, 0.5, 2.0)]);
        assert_eq!(shoot.acuity, 1.0);
        assert_eq!(shoot.judge(&m(1.0, 0.5, 2.0)).issues, 0);
        assert_eq!(shoot.judge(&m(0.3, 0.5, 2.0)).issues, SOFT);
        assert_eq!(shoot.judge(&m(1.0, 0.08, 2.0)).issues, DARK);
        assert_eq!(shoot.judge(&m(1.0, 0.9, 2.0)).issues, BRIGHT);
        assert_eq!(shoot.judge(&m(1.0, 0.5, 9.0)).issues, NOISY);
        // Noise twice the median but under the floor is fine.
        assert_eq!(shoot.judge(&m(1.0, 0.5, 4.5)).issues, 0);
    }

    #[test]
    fn scores_rank_clean_photos_first() {
        let shoot = Shoot::new(&[m(1.0, 0.5, 2.0)]);
        let clean = shoot.judge(&m(1.0, 0.5, 2.0)).score;
        let soft = shoot.judge(&m(0.2, 0.5, 2.0)).score;
        let noisy = shoot.judge(&m(1.0, 0.5, 12.0)).score;
        assert!(clean >= 95, "{clean}");
        assert!(soft <= 45 && noisy < clean, "{soft} {noisy}");
        assert_eq!(reasons(SOFT | NOISY), ["soft focus", "noisy"]);
        assert!(Shoot::new(&[]).judge(&m(1.0, 0.5, 2.0)).score > 90);
    }
}
