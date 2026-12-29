use album_imaging::testkit;
use album_layout::{contrast, rgb, tokens};

use super::*;
use crate::cache::write_atomically;

/// Mostly beige with a teal dress and dark hair.
fn scene() -> Vec<[u8; 3]> {
    let mut px = vec![[222, 205, 190]; 300];
    px.extend(vec![[20, 120, 125]; 90]);
    px.extend(vec![[25, 20, 18]; 60]);
    px.extend(vec![[205, 150, 120]; 60]);
    px
}

#[test]
fn the_dress_gives_the_colours() {
    let style = Palette::of_style(tokens("minimal-classic"));
    let p = shades(standing_out(&scene()).unwrap(), style.clone());
    let (h, ..) = hsl(rgb(&p.accent));
    assert!((170.0..195.0).contains(&h), "teal, not beige: {p:?}");
    for c in [&p.soft, &p.deep] {
        assert!((hsl(rgb(c)).0 - h).abs() < 5.0, "one hue: {p:?}");
    }
    assert!(contrast(rgb(&p.soft), rgb(&p.deep)) > 7.0);
    assert_eq!((p.ink, p.paper), (style.ink, style.paper));
}

#[test]
fn grey_photos_give_greys() {
    let grey: Vec<[u8; 3]> = (0..200).map(|v| [v + 20, v + 20, v + 22]).collect();
    let style = Palette::of_style(tokens("minimal-classic"));
    let p = shades(standing_out(&grey).unwrap(), style);
    let [r, g, b] = rgb(&p.accent);
    assert!((r - g).abs() < 0.08 && (g - b).abs() < 0.08, "{p:?}");
}

#[test]
fn the_cut_counts_every_pixel() {
    let cut = median_cut(&scene(), GROUPS);
    assert_eq!(cut.iter().map(|(_, n)| n).sum::<usize>(), scene().len());
    assert_eq!(cut.len(), 4, "four shades, no more groups than that");
    assert!(median_cut(&[], GROUPS).is_empty());
}

#[test]
fn hues_survive_the_round_trip() {
    for c in ["#148078", "#B0683C", "#7A1FA2", "#F4E3C1", "#808080"] {
        let (h, s, l) = hsl(rgb(c));
        assert_eq!(hex(rgb_of(h, s, l)), c);
    }
}

#[test]
fn photos_without_thumbnails_leave_the_styles_colours() {
    let dir = tempfile::tempdir().unwrap();
    let colors = SpreadColors::new(dir.path().to_owned());
    let t = tokens("minimal-classic");
    let photo = |fp: &str| {
        Some(PhotoRef {
            id: 1,
            fp: fp.into(),
        })
    };
    let photos = [photo("ab12"), None];
    let look = colors.look(&photos, t);
    assert_eq!(look.palette, Palette::of_style(t));
    assert_eq!(look.thumbs, [None, None]);

    // Its thumbnail arrives: the same photos now give their own colours, each time the same.
    let path = cache_path(dir.path(), "ab12", CachedImage::Thumb);
    write_atomically(&path, &testkit::jpeg(120, 80, 7)).unwrap();
    let look = colors.look(&photos, t);
    let thumb = look.thumbs[0].as_ref().unwrap();
    assert_eq!((thumb.width, thumb.pixels.len()), (24, 24 * 16));
    assert_eq!(colors.look(&photos, t), look);
}
