use skia_safe::canvas::SaveLayerRec;
use skia_safe::{AlphaType, Color, Color4f, ColorType, ImageInfo, surfaces};

use super::*;

const PX_PER_MM: f32 = 8.0;
const W: f32 = 40.0;
const H: f32 = 30.0;

/// The alphas of a red `W × H` mm frame with a dry-brush edge, at 8 px per mm.
fn brushed(shape: MaskShape, size: f64, seed: u32) -> (usize, Vec<u8>) {
    brushed_with(shape, size, seed, 0.0, true)
}

fn brushed_with(
    shape: MaskShape,
    size: f64,
    seed: u32,
    radius: f32,
    skip: bool,
) -> (usize, Vec<u8>) {
    let (pw, ph) = ((W * PX_PER_MM) as i32, (H * PX_PER_MM) as i32);
    let mut surface = surfaces::raster_n32_premul((pw, ph)).unwrap();
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    canvas.scale((PX_PER_MM, PX_PER_MM));
    canvas.save_layer(&SaveLayerRec::default());
    canvas.draw_rect(
        Rect::from_wh(W, H),
        &Paint::new(Color4f::new(1.0, 0.0, 0.0, 1.0), None),
    );
    brush_pass(
        canvas,
        &Brush { size },
        shape,
        (W, H, [radius; 4]),
        seed,
        skip,
    );
    canvas.restore();
    let info = ImageInfo::new((pw, ph), ColorType::RGBA8888, AlphaType::Unpremul, None);
    let mut px = vec![0u8; (pw * ph * 4) as usize];
    assert!(surface.read_pixels(&info, &mut px, pw as usize * 4, (0, 0)));
    (
        pw as usize,
        px.as_chunks::<4>().0.iter().map(|p| p[3]).collect(),
    )
}

fn at(alpha: &(usize, Vec<u8>), x_mm: f32, y_mm: f32) -> u8 {
    let (w, a) = alpha;
    a[(y_mm * PX_PER_MM) as usize * w + (x_mm * PX_PER_MM) as usize]
}

#[test]
fn the_shader_compiles() {
    RuntimeEffect::make_for_shader(brush_source(), None).expect("brush.sksl compiles");
}

#[test]
fn opaque_inside_gone_at_the_edge_and_ragged_in_the_band() {
    // Size 0.5 of half the shorter side: a 7.5 mm band.
    let a = brushed(MaskShape::Rect, 0.5, 7);
    assert_eq!(at(&a, 20.0, 15.0), 255, "centre");
    assert_eq!(at(&a, 20.0, 8.0), 255, "just inside the band");
    // Along the top edge, 0.3 mm in: mostly eaten away.
    let edge: Vec<u8> = (1..39).map(|x| at(&a, x as f32, 0.3)).collect();
    let kept = edge.iter().filter(|&&v| v > 128).count();
    assert!(kept < edge.len() / 4, "edge kept {kept} of {}", edge.len());
    // Halfway into the band: some kept, some not (ragged, not a plain fade).
    let mid: Vec<u8> = (0..W as usize * 8)
        .map(|x| at(&a, x as f32 / 8.0, 3.0))
        .collect();
    let on = mid.iter().filter(|&&v| v > 200).count();
    let off = mid.iter().filter(|&&v| v < 55).count();
    assert!(on > 20 && off > 20, "band row on {on}, off {off}");
}

#[test]
fn shapes_follow_their_outline() {
    let oval = brushed(MaskShape::Oval, 0.2, 3);
    assert_eq!(at(&oval, 1.0, 1.0), 0, "outside the oval");
    assert_eq!(at(&oval, 20.0, 15.0), 255);
    let arch = brushed(MaskShape::Arch, 0.2, 3);
    assert_eq!(at(&arch, 2.0, 2.0), 0, "above the arch's shoulder");
    assert_eq!(at(&arch, 20.0, 22.0), 255);
}

#[test]
fn the_skipped_interior_is_inside_the_band_for_every_shape() {
    // Every pixel the interior skips must be one the shader would leave opaque.
    for shape in MaskShape::ALL {
        for size in [0.05, 0.3, 1.0] {
            let width = brush_width(&Brush { size }, W, H);
            let Some(inner) = brush_interior(shape, W, H, [3.0; 4], width) else {
                continue;
            };
            let a = brushed_with(shape, size, 4, 3.0, false);
            let (x0, y0) = (inner.left * PX_PER_MM, inner.top * PX_PER_MM);
            let (x1, y1) = (inner.right * PX_PER_MM, inner.bottom * PX_PER_MM);
            for y in (y0.ceil() as usize..y1.floor() as usize).step_by(3) {
                for x in (x0.ceil() as usize..x1.floor() as usize).step_by(3) {
                    let v = a.1[y * a.0 + x];
                    assert_eq!(v, 255, "{shape:?} size {size} at {x},{y}");
                }
            }
        }
    }
}

#[test]
fn the_seed_moves_the_pattern() {
    let a = brushed(MaskShape::Rect, 0.4, 11);
    assert_eq!(
        a,
        brushed(MaskShape::Rect, 0.4, 11),
        "same seed, same pixels"
    );
    assert_ne!(a.1, brushed(MaskShape::Rect, 0.4, 12).1, "another seed");
}
