//! Colours for an album design, from the photos on the spread: a pale tint, the colour that
//! stands out (a dress, the flowers) and its dark shade. Photos are read from the thumbnail
//! cache and kept very small in memory.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use album_doc::PhotoRef;
use album_imaging::tiny;
use album_layout::{Look, Palette, Rgb, Thumb, Tokens, hex};

use crate::cache::{CachedImage, cache_path};

/// The longer side photos are kept at, in pixels.
const EDGE: u32 = 24;
/// Photos kept before starting again: about 5 MB.
const KEPT: usize = 4000;
/// Groups the photos' colours are cut into.
const GROUPS: usize = 12;
/// Below this chroma (0–1) a colour counts as grey.
const GREY: f64 = 0.08;

pub struct SpreadColors {
    cache: PathBuf,
    seen: Mutex<HashMap<String, Arc<Thumb>>>,
}

impl SpreadColors {
    /// Reads thumbnails under `cache`, the previews' folder.
    pub fn new(cache: PathBuf) -> Self {
        Self {
            cache,
            seen: Mutex::new(HashMap::new()),
        }
    }

    /// What a design is dressed with for these photos. The style's own colours when none of
    /// them has a thumbnail yet.
    pub fn look(&self, photos: &[Option<PhotoRef>], tokens: &Tokens) -> Look {
        let thumbs: Vec<_> = photos
            .iter()
            .map(|p| p.as_ref().and_then(|p| self.thumb(&p.fp)))
            .collect();
        let pixels: Vec<[u8; 3]> = thumbs
            .iter()
            .flatten()
            .flat_map(|t| t.pixels.iter().copied())
            .collect();
        let style = Palette::of_style(tokens);
        let palette = match standing_out(&pixels) {
            Some(accent) => shades(accent, style),
            None => style,
        };
        Look { palette, thumbs }
    }

    fn thumb(&self, fp: &str) -> Option<Arc<Thumb>> {
        if fp.is_empty() {
            return None;
        }
        let lock = || self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(t) = lock().get(fp) {
            return Some(t.clone());
        }
        // A photo whose thumbnail is not made yet is tried again next time.
        let bytes = std::fs::read(cache_path(&self.cache, fp, CachedImage::Thumb)).ok()?;
        let (width, pixels) = tiny(&bytes, EDGE)
            .inspect_err(|err| tracing::warn!(%err, "could not read a thumbnail's colours"))
            .ok()?;
        let thumb = Arc::new(Thumb {
            width: width as usize,
            pixels,
        });
        let mut seen = lock();
        if seen.len() >= KEPT {
            seen.clear();
        }
        seen.insert(fp.to_owned(), thumb.clone());
        Some(thumb)
    }
}

/// The colour people see first: strong, and with enough of it. None without pixels.
fn standing_out(pixels: &[[u8; 3]]) -> Option<Rgb> {
    let groups = median_cut(pixels, GROUPS);
    let all = pixels.len().max(1) as f64;
    let weight = |(c, n): &(Rgb, usize)| {
        let (h, _, l) = hsl(*c);
        let chroma =
            c.iter().fold(0.0, |a: f64, v| a.max(*v)) - c.iter().fold(1.0, |a: f64, v| a.min(*v));
        // Skin and wood are in every photo: they stand out less than their strength says.
        let skin = if (8.0..40.0).contains(&h) && chroma < 0.5 {
            0.5
        } else {
            1.0
        };
        let light = if (0.1..0.92).contains(&l) { 1.0 } else { 0.3 };
        chroma * skin * light * (*n as f64 / all).sqrt()
    };
    groups
        .into_iter()
        .max_by(|a, b| weight(a).total_cmp(&weight(b)))
        .map(|(c, _)| c)
}

/// The design's colours from the one that stands out, all of one hue so they sit together.
fn shades(color: Rgb, style: Palette) -> Palette {
    let (h, s, l) = hsl(color);
    let chroma = s * (1.0 - (2.0 * l - 1.0).abs());
    let s = if chroma < GREY { s.min(0.06) } else { s };
    Palette {
        soft: hex(rgb_of(h, s.min(0.4), 0.9)),
        accent: hex(rgb_of(h, s.min(0.55), l.clamp(0.34, 0.5))),
        deep: hex(rgb_of(h, s.min(0.45), 0.17)),
        ..style
    }
}

/// Up to `count` colours standing for `pixels`, with how many pixels each stands for: the group
/// with the widest range is cut at its median, over and over.
fn median_cut(pixels: &[[u8; 3]], count: usize) -> Vec<(Rgb, usize)> {
    if pixels.is_empty() {
        return Vec::new();
    }
    let widest = |g: &[[u8; 3]]| {
        (0..3)
            .map(|c| {
                let lo = g.iter().map(|p| p[c]).min().unwrap_or(0);
                let hi = g.iter().map(|p| p[c]).max().unwrap_or(0);
                (hi - lo, c)
            })
            .max()
            .unwrap_or((0, 0))
    };
    let mut groups = vec![pixels.to_vec()];
    while groups.len() < count {
        let Some((i, (range, channel))) = groups
            .iter()
            .enumerate()
            .map(|(i, g)| (i, widest(g)))
            .max_by_key(|(_, (range, _))| *range)
        else {
            break;
        };
        if range == 0 {
            break;
        }
        let mut group = groups.swap_remove(i);
        group.sort_unstable_by_key(|p| p[channel]);
        // Pixels of one shade stay together: cut where the value changes, nearest the middle.
        let value = group[group.len() / 2][channel];
        let below = group.partition_point(|p| p[channel] < value);
        let at = if below > 0 {
            below
        } else {
            group.partition_point(|p| p[channel] <= value)
        };
        let rest = group.split_off(at);
        groups.push(group);
        groups.push(rest);
    }
    groups
        .into_iter()
        .map(|g| {
            let n = g.len();
            let sum = g.iter().fold([0.0; 3], |mut s, p| {
                for (s, v) in s.iter_mut().zip(p) {
                    *s += f64::from(*v);
                }
                s
            });
            (sum.map(|v| v / n as f64 / 255.0), n)
        })
        .collect()
}

/// Hue in degrees, saturation and lightness 0–1.
fn hsl([r, g, b]: Rgb) -> (f64, f64, f64) {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2.0, max - min);
    if d < 1e-9 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-9);
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s.min(1.0), l)
}

fn rgb_of(h: f64, s: f64, l: f64) -> Rgb {
    let a = s * l.min(1.0 - l);
    [0.0, 8.0, 4.0].map(|n| {
        let k = (n + h / 30.0) % 12.0;
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    })
}

#[cfg(test)]
#[path = "spread_colors_tests.rs"]
mod tests;
