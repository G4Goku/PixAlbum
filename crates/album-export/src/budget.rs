//! Memory for the spreads in flight: an estimate per spread, and a budget they share.

use std::sync::{Condvar, Mutex, PoisonError};

use album_doc::{Album, Background, Element};

use crate::compose::device;
use crate::settings::{ExportSettings, Split};
use crate::source::Depth;

/// Memory a spread needs while it is made: its picture (twice when cut into pages), the
/// compositing surface, its photo layers and one decoded original.
pub(crate) fn estimate(
    album: &Album,
    index: usize,
    settings: &ExportSettings,
    depth: Depth,
    band_bytes: usize,
) -> usize {
    let bps = if depth == Depth::Sixteen { 2.0 } else { 1.0 };
    let d = device(album, settings.px_per_mm());
    let px = f64::from(d.width) * f64::from(d.height);
    let copies = if settings.split == Split::Pages {
        2.0
    } else {
        1.0
    };
    let px_per_mm2 = f64::from(settings.px_per_mm()).powi(2);
    let trim = album.preset.spread();
    let b = album.preset.bleed_mm;
    let visible = |x: f64, y: f64, w: f64, h: f64| {
        let (x0, y0) = (x.max(-b), y.max(-b));
        let (x1, y1) = ((x + w).min(trim.w + b), (y + h).min(trim.h + b));
        (x1 - x0).max(0.0) * (y1 - y0).max(0.0) * px_per_mm2
    };
    let spread = &album.spreads[index];
    let mut layer_px = if matches!(spread.background, Background::Image { .. }) {
        px
    } else {
        0.0
    };
    for e in &spread.elements {
        if let Element::Photo(f) = e
            && f.photo.is_some()
            && !f.hidden
        {
            let r = f.rect;
            layer_px +=
                visible(r.x, r.y, r.w, r.h) * if f.rotation % 360.0 == 0.0 { 1.0 } else { 4.0 };
        }
    }
    const ORIGINAL: f64 = 150e6;
    (px * 3.0 * bps * copies + layer_px * 4.0 * bps + ORIGINAL * bps) as usize + band_bytes
}

/// Memory shared by the spreads in flight. One spread may always run, however large.
pub(crate) struct Budget {
    limit: usize,
    used: Mutex<usize>,
    freed: Condvar,
}

impl Budget {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            limit,
            used: Mutex::new(0),
            freed: Condvar::new(),
        }
    }

    pub(crate) fn reserve(&self, bytes: usize) {
        let mut used = lock(&self.used);
        while *used > 0 && *used + bytes > self.limit {
            used = self
                .freed
                .wait(used)
                .unwrap_or_else(PoisonError::into_inner);
        }
        *used += bytes;
    }

    pub(crate) fn release(&self, bytes: usize) {
        *lock(&self.used) -= bytes;
        self.freed.notify_all();
    }
}

pub(crate) fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_budget_lets_one_large_spread_through() {
        let b = Budget::new(100);
        b.reserve(500);
        b.release(500);
        b.reserve(60);
        b.reserve(0);
        assert_eq!(*lock(&b.used), 60);
    }
}
