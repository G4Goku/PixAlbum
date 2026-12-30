//! Checks over the whole seed library on every built-in preset and style.

use std::collections::HashSet;

use album_doc::{Rect, builtin_presets};

use super::*;

const EPS: f64 = 1e-6;

fn spec(json: &str) -> LayoutSpec {
    serde_json::from_str(json).unwrap()
}

fn refused(specs: &[&str], why: &str) {
    let specs: Vec<_> = specs.iter().map(|s| spec(s)).collect();
    let err = Library::from_specs(&specs).unwrap_err().to_string();
    assert!(err.contains(why), "{err}");
}

#[test]
fn the_seed_library_loads() {
    let lib = Library::builtin();
    let n = |f: &dyn Fn(&Layout) -> bool| lib.layouts().iter().filter(|l| f(l)).count();
    assert!(
        lib.layouts().len() >= 150,
        "{} layouts",
        lib.layouts().len()
    );
    assert_eq!(n(&|l| l.scope == Scope::Page), 53);
    assert_eq!(n(&|l| l.fold), 14);
    assert!(lib.get("s6-L-L").is_some_and(|l| l.photos == 6));
    // Ids say how many photos a layout holds: p3-…, f5-…, s12-….
    for l in lib.layouts() {
        let digits: String = l.id[1..].chars().take_while(char::is_ascii_digit).collect();
        assert_eq!(digits.parse::<usize>().ok(), Some(l.photos), "{}", l.id);
    }
}

#[test]
fn every_page_layout_is_paired() {
    let lib = Library::builtin();
    let text = include_str!("../../../assets/templates/layouts.json");
    let specs: Vec<LayoutSpec> = serde_json::from_str(text).unwrap();
    let used: HashSet<_> = specs
        .iter()
        .flat_map(|s| s.pages.iter().flatten())
        .map(|r| r.trim_start_matches('~').trim_start_matches('@'))
        .collect();
    for l in lib.layouts().iter().filter(|l| l.scope == Scope::Page) {
        assert!(used.contains(l.id.as_str()), "{} is in no spread", l.id);
    }
}

#[test]
fn bad_entries_are_refused() {
    refused(
        &[r#"{"id": "a", "scope": "page", "layout": "S"}"#; 2],
        "used twice",
    );
    refused(
        &[r#"{"id": "a", "scope": "spread", "pages": ["@b", "_"]}"#],
        "no page layout b",
    );
    refused(
        &[r#"{"id": "a", "scope": "spread", "pages": ["~S", "_"]}"#],
        "~ goes before",
    );
    refused(
        &[r#"{"id": "a", "scope": "spread", "layout": "S"}"#],
        "set fold",
    );
    refused(
        &[r#"{"id": "a", "scope": "page", "fold": true, "layout": "S"}"#],
        "never crosses",
    );
    refused(
        &[r#"{"id": "a", "scope": "spread", "fold": true, "pages": ["S", "S"]}"#],
        "never cross",
    );
    refused(
        &[r#"{"id": "a", "scope": "page", "pages": ["S", "S"]}"#],
        "belong to a spread",
    );
    refused(
        &[r#"{"id": "a", "scope": "page", "layout": "_"}"#],
        "1 to 30 photos",
    );
    refused(
        &[r#"{"id": "a", "scope": "spread", "pages": ["_", "_"]}"#],
        "1 to 30 photos",
    );
    refused(&[r#"{"id": "a", "scope": "page"}"#], "one of layout");
    refused(
        &[r#"{"id": "a", "scope": "page", "layout": "S", "free": []}"#],
        "one of layout",
    );
    refused(
        &[r#"{"id": "a", "scope": "page", "free": [{"x": 0.5, "y": 0, "w": 0.9, "h": 1}]}"#],
        "outside the page",
    );
    refused(
        &[r#"{"id": "a", "scope": "page", "layout": "row(S)"}"#],
        "two parts",
    );
    assert!(matches!(
        Library::from_json("[{]"),
        Err(LayoutError::Json(_))
    ));
}

#[test]
fn page_references_resolve_and_mirror() {
    let lib = Library::builtin();
    let pages = |id: &str| match &lib.get(id).unwrap().parts {
        Parts::Pages(p) => p.clone(),
        other => panic!("{id}: {other:?}"),
    };
    let page = |id: &str| match &lib.get(id).unwrap().parts {
        Parts::Whole(n) => n.clone(),
        other => panic!("{id}: {other:?}"),
    };
    let [left, right] = pages("s6-L-L");
    assert_eq!(left, Some(page("p3-L")));
    assert_eq!(right, Some(page("p3-L").mirrored()));
    assert_eq!(pages("s1-left")[1], None);
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x + EPS < b.x + b.w && b.x + EPS < a.x + a.w && a.y + EPS < b.y + b.h && b.y + EPS < a.y + a.h
}

/// The space between two rects that do not overlap.
fn space(a: Rect, b: Rect) -> f64 {
    let dx = (b.x - (a.x + a.w)).max(a.x - (b.x + b.w));
    let dy = (b.y - (a.y + a.h)).max(a.y - (b.y + b.h));
    dx.max(dy)
}

#[test]
fn placed_layouts_keep_the_rules_on_every_preset_and_style() {
    let lib = Library::builtin();
    let mut checked = 0;
    for p in builtin_presets() {
        let fold = p.fold_x().unwrap();
        let s = p.spread();
        for style in styles_with_tokens() {
            let t = tokens_for(style, p);
            for fit in lib.fitting(p, style) {
                let id = format!("{} on {} in {style}", fit.layout.id, p.id);
                let slots = &fit.slots;
                assert_eq!(slots.len(), fit.layout.photos, "{id}");
                assert_eq!(signature(slots).len(), slots.len(), "{id}");
                let crossing = slots
                    .iter()
                    .filter(|x| x.rect.x + EPS < fold && fold < x.rect.x + x.rect.w - EPS)
                    .count();
                if fit.layout.fold {
                    assert!(crossing > 0, "{id}: a fold layout crosses the fold");
                } else {
                    assert_eq!(crossing, 0, "{id}: crosses the fold");
                }
                for (i, a) in slots.iter().enumerate() {
                    let r = a.rect;
                    let b = p.bleed_mm;
                    assert!(
                        r.x >= -b - EPS
                            && r.y >= -b - EPS
                            && r.x + r.w <= s.w + b + EPS
                            && r.y + r.h <= s.h + b + EPS,
                        "{id}: slot {i} leaves the bleed box"
                    );
                    if !a.bleeds {
                        let safe = p.safe_mm - EPS;
                        assert!(
                            r.x >= safe
                                && r.y >= safe
                                && r.x + r.w <= s.w - safe
                                && r.y + r.h <= s.h - safe,
                            "{id}: slot {i} leaves the safe area"
                        );
                        let band = p.gutter_mm - EPS;
                        if !fit.layout.fold {
                            assert!(
                                r.x + r.w <= fold - band || r.x >= fold + band,
                                "{id}: slot {i} is in the gutter"
                            );
                        }
                    }
                    for (j, c) in slots.iter().enumerate().skip(i + 1) {
                        assert!(!overlap(r, c.rect), "{id}: slots {i} and {j} overlap");
                        let same_page = (r.x < fold) == (c.rect.x < fold);
                        if fit.layout.fold || same_page {
                            let gap = space(r, c.rect);
                            assert!(gap >= t.gap_mm - EPS, "{id}: slots {i}, {j} {gap} apart");
                        }
                    }
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 5000, "{checked} placed layouts checked");
}

#[test]
fn every_layout_fits_some_preset() {
    let lib = Library::builtin();
    for l in lib.layouts() {
        let fits = builtin_presets().iter().any(|p| {
            let t = tokens_for("editorial", p);
            let mut one = p.clone();
            if l.scope == Scope::Page {
                one.pages_per_spread = 1;
            }
            place(l, &one, &t).is_some_and(|s| usable(&s))
        });
        assert!(fits, "{} fits no preset", l.id);
    }
}

#[test]
fn every_preset_has_layouts_for_each_photo_count() {
    let lib = Library::builtin();
    for p in builtin_presets() {
        for style in styles_with_tokens() {
            let fits = lib.fitting(p, style);
            let most = (2 * tokens(style).max_per_page).min(12);
            for n in 1..=most {
                let count = fits.iter().filter(|f| f.layout.photos == n).count();
                let want = if style == "editorial" && n <= 10 {
                    3
                } else {
                    1
                };
                assert!(
                    count >= want,
                    "{} in {style}: {count} layouts for {n}",
                    p.id
                );
            }
        }
    }
}

#[test]
fn styles_shape_what_is_offered() {
    let lib = Library::builtin();
    let p = builtin_presets()
        .iter()
        .find(|p| p.id == "sheet-12x36")
        .unwrap();
    let fine = lib.fitting(p, "fine-art");
    assert!(
        fine.iter().all(|f| f.slots.iter().all(|s| !s.bleeds)),
        "fine art never bleeds"
    );
    assert!(fine.iter().all(|f| f.layout.photos <= 4));
    let bold = lib.fitting(p, "modern-bold");
    assert!(bold.iter().any(|f| f.layout.id == "f1-panorama"));
    let press = builtin_presets()
        .iter()
        .find(|p| p.id == "a4-landscape")
        .unwrap();
    assert!(
        lib.fitting(press, "modern-bold")
            .iter()
            .all(|f| !f.layout.fold)
    );
}

#[test]
fn the_album_designs_load_beside_the_seed_library() {
    let designs = Library::album_designs();
    for d in designs.layouts() {
        assert!(
            !d.patterns.is_empty(),
            "{} has no pattern to choose it by",
            d.id
        );
    }
    assert_eq!(designs.layouts().len(), 257);
    let p = builtin_presets()
        .iter()
        .find(|p| p.id == "square-12")
        .unwrap();
    let t = tokens_for("editorial", p);
    for l in designs.layouts() {
        assert!(Library::builtin().get(&l.id).is_none(), "{}", l.id);
        assert!(matches!(l.parts, Parts::Free(_)) && l.scope == Scope::Spread);
        let slots = place(l, p, &t).unwrap();
        let heroes = slots.iter().filter(|s| s.role == Role::Hero).count();
        assert_eq!(heroes, 1, "{}", l.id);
        for s in &slots {
            assert!(s.rect.w > 10.0 && s.rect.h > 10.0, "{}: {s:?}", l.id);
        }
        let fold = p.fold_x().unwrap();
        let crosses = slots
            .iter()
            .any(|s| s.rect.x + 0.1 < fold && fold < s.rect.x + s.rect.w - 0.1);
        assert_eq!(l.fold, crosses, "{}", l.id);
    }
}

#[test]
fn design_photos_off_the_page_end_at_the_bleed() {
    let hang = Library::album_designs().get("a03-hang-under").unwrap();
    let mut bleeds = HashSet::new();
    for p in builtin_presets().iter().filter(|p| p.fold_x().is_some()) {
        let slots = place(hang, p, &tokens_for("editorial", p)).unwrap();
        let (b, s) = (p.bleed_mm, p.spread());
        let left: Rect = slots[0].rect;
        assert!(slots[0].bleeds && (left.x + b).abs() < EPS && (left.y + b).abs() < EPS);
        assert!((left.y + left.h - s.h - b).abs() < EPS, "{}", p.id);
        let right = slots[1].rect;
        assert!((right.x + right.w - s.w - b).abs() < EPS, "{}", p.id);
        assert!(!slots[2].bleeds, "the pair stays inside: {}", p.id);
        bleeds.insert(b.to_bits());
    }
    assert!(bleeds.len() >= 2, "presets with different bleeds");
}
