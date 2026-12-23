//! Where a photo lands inside its frame. Shared with `packages/renderer/src/placement.ts`; both
//! are tested against `fixtures/render/crop-cases.json`.

use album_doc::Crop;

/// The photo's rectangle in the frame's own millimetres (origin at the frame's top-left).
/// Parts outside the frame are clipped when drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Scales the photo so it just fills the frame, times `crop.zoom`, then puts the crop centre
/// in the middle of the frame, but never so far that the frame shows past the photo's edge.
/// Along an axis where the photo is smaller than the frame (a zoom below 1), it is centred.
pub fn photo_placement(iw: f64, ih: f64, fw: f64, fh: f64, crop: Crop) -> Placement {
    if !(iw > 0.0 && ih > 0.0 && fw > 0.0 && fh > 0.0) {
        return Placement {
            x: 0.0,
            y: 0.0,
            w: fw.max(0.0),
            h: fh.max(0.0),
        };
    }
    let scale = (fw / iw).max(fh / ih) * crop.zoom;
    let (w, h) = (iw * scale, ih * scale);
    Placement {
        x: axis(fw, w, crop.cx),
        y: axis(fh, h, crop.cy),
        w,
        h,
    }
}

fn axis(frame: f64, size: f64, centre: f64) -> f64 {
    if size <= frame {
        (frame - size) / 2.0
    } else {
        (frame / 2.0 - centre * size).clamp(frame - size, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crop(cx: f64, cy: f64, zoom: f64) -> Crop {
        Crop { cx, cy, zoom }
    }

    #[test]
    fn a_landscape_photo_fills_a_square_frame_centred() {
        let p = photo_placement(600.0, 400.0, 100.0, 100.0, Crop::default());
        assert_eq!((p.w, p.h), (150.0, 100.0));
        assert_eq!((p.x, p.y), (-25.0, 0.0));
    }

    #[test]
    fn the_crop_centre_moves_the_photo_but_never_past_its_edge() {
        let left = photo_placement(600.0, 400.0, 100.0, 100.0, crop(0.0, 0.5, 1.0));
        assert_eq!(left.x, 0.0, "clamped at the photo's left edge");
        let right = photo_placement(600.0, 400.0, 100.0, 100.0, crop(1.0, 0.5, 1.0));
        assert_eq!(right.x, -50.0, "clamped at the photo's right edge");
        let zoomed = photo_placement(600.0, 400.0, 100.0, 100.0, crop(0.25, 0.75, 2.0));
        assert_eq!((zoomed.w, zoomed.h), (300.0, 200.0));
        assert_eq!((zoomed.x, zoomed.y), (-25.0, -100.0));
    }

    #[test]
    fn a_zoom_below_one_fits_the_photo_with_bands() {
        let p = photo_placement(600.0, 400.0, 100.0, 100.0, crop(0.0, 1.0, 2.0 / 3.0));
        assert!((p.w - 100.0).abs() < 1e-9 && (p.h - 200.0 / 3.0).abs() < 1e-9);
        assert!(p.x.abs() < 1e-9, "fills the width exactly");
        assert!(
            (p.y - 50.0 / 3.0).abs() < 1e-9,
            "centred down, whatever cy says"
        );
    }

    #[test]
    fn degenerate_sizes_cover_the_frame() {
        let p = photo_placement(0.0, 400.0, 100.0, 50.0, Crop::default());
        assert_eq!((p.x, p.y, p.w, p.h), (0.0, 0.0, 100.0, 50.0));
    }
}
