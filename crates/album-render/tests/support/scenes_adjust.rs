//! The adjustment scenes: spread 15 (each control) and spread 16 (the built-in looks).

use album_doc::{Adjust, Crop, Element, builtin_looks};

use super::{Builder, color, rect, stroke};

/// Six frames on a 3 × 2 grid, photos 1 and 2 in turn, then one turned and bordered frame
/// (export draws that one with its cubic resampler).
fn grid(b: &mut Builder, index: usize, adjusts: Vec<Adjust>, turned: Adjust) {
    let fill = Crop::default();
    let mut frames = Vec::new();
    for (i, adjust) in adjusts.into_iter().enumerate() {
        let (col, row) = ((i % 3) as f64, (i / 3) as f64);
        let mut f = b.frame(
            rect(6.0 + 50.0 * col, 5.0 + 27.0 * row, 46.0, 23.0),
            1 + (i as u32 % 2),
            fill,
        );
        f.adjust = Some(adjust);
        frames.push(Element::Photo(f));
    }
    let mut mixed = b.frame(rect(60.0, 18.0, 40.0, 24.0), 1, fill);
    mixed.rotation = 8.0;
    mixed.border = stroke(0.8, "#F7F1EB");
    mixed.adjust = Some(turned);
    frames.push(Element::Photo(mixed));
    b.set(index, color("#1E1E1E"), frames);
}

pub(super) fn photo_adjust(b: &mut Builder, index: usize) {
    let base = Adjust::default;
    let adjusts = vec![
        Adjust {
            exposure: 1.0,
            ..base()
        },
        Adjust {
            exposure: -1.0,
            ..base()
        },
        Adjust {
            contrast: 60.0,
            ..base()
        },
        Adjust {
            warmth: 60.0,
            ..base()
        },
        Adjust {
            warmth: -60.0,
            saturation: 40.0,
            ..base()
        },
        Adjust {
            mono: true,
            ..base()
        },
    ];
    let turned = Adjust {
        exposure: 0.4,
        contrast: 30.0,
        warmth: 25.0,
        saturation: -20.0,
        ..base()
    };
    grid(b, index, adjusts, turned);
}

pub(super) fn photo_looks(b: &mut Builder, index: usize) {
    let look = |id: &str, amount: f64| Adjust {
        look: Some(id.into()),
        look_amount: amount,
        ..Adjust::default()
    };
    let adjusts = builtin_looks()
        .iter()
        .map(|info| look(&info.id, 100.0))
        .collect();
    let turned = Adjust {
        warmth: 20.0,
        mono: true,
        ..look("rich-contrast", 50.0)
    };
    grid(b, index, adjusts, turned);
}
