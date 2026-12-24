use album_doc::builtin_presets;

use super::*;
use crate::style::tokens_for;
use crate::template::{LayoutSpec, Scope};

fn preset(id: &str) -> Preset {
    builtin_presets()
        .iter()
        .find(|p| p.id == id)
        .unwrap()
        .clone()
}

fn layout(json: &str) -> Layout {
    let spec: LayoutSpec = serde_json::from_str(json).unwrap();
    crate::Library::from_specs(&[spec]).unwrap().layouts()[0].clone()
}

fn near(a: Rect, b: [f64; 4]) {
    let got = [a.x, a.y, a.w, a.h];
    for (g, w) in got.iter().zip(b) {
        assert!((g - w).abs() < 1e-6, "{got:?} is not {b:?}");
    }
}

#[test]
fn pages_keep_margins_and_gaps() {
    // 12 × 12 layflat: bleed 5, safe 8, gutter 6; Minimal Classic: margin 22, gap 6.
    let p = preset("square-12");
    let t = tokens_for("minimal-classic", &p);
    let l = layout(r#"{"id": "a", "scope": "spread", "pages": ["row(S, S)", "_"]}"#);
    let slots = place(&l, &p, &t).unwrap();
    let w = (304.8 - 44.0 - 6.0) / 2.0;
    near(slots[0].rect, [22.0, 22.0, w, 260.8]);
    near(slots[1].rect, [22.0 + w + 6.0, 22.0, w, 260.8]);
    assert!(slots.iter().all(|s| !s.bleeds && s.role == Role::Normal));
}

#[test]
fn the_gutter_wins_over_a_thin_margin() {
    // A4 press book: gutter 12, safe 6; Modern Bold's 12 mm margin shrinks to 8.27 on A4.
    let p = preset("a4-portrait");
    let t = tokens_for("modern-bold", &p);
    assert!(t.margin_mm < p.gutter_mm);
    let l = layout(r#"{"id": "a", "scope": "spread", "pages": ["S", "S"]}"#);
    let slots = place(&l, &p, &t).unwrap();
    near(
        slots[0].rect,
        [
            t.margin_mm,
            t.margin_mm,
            210.0 - t.margin_mm - 12.0,
            297.0 - 2.0 * t.margin_mm,
        ],
    );
    assert!((slots[1].rect.x - (210.0 + 12.0)).abs() < 1e-6);
}

#[test]
fn bleeds_run_to_the_trim_and_the_fold() {
    let p = preset("square-12");
    let t = tokens_for("editorial", &p);
    let l = layout(r#"{"id": "a", "scope": "spread", "pages": ["H!", "H^"]}"#);
    let slots = place(&l, &p, &t).unwrap();
    // All: past the trim by the bleed on three sides, up to the fold on the fourth.
    near(slots[0].rect, [-5.0, -5.0, 304.8 + 5.0, 304.8 + 10.0]);
    // Outer: the fold side keeps its margin.
    let m = t.margin_mm;
    near(
        slots[1].rect,
        [304.8 + m, -5.0, 304.8 - m + 5.0, 304.8 + 10.0],
    );
    assert!(slots.iter().all(|s| s.bleeds && s.role == Role::Hero));
}

#[test]
fn only_edges_on_the_margin_bleed() {
    let p = preset("square-12");
    let t = tokens_for("editorial", &p);
    let l = layout(r#"{"id": "a", "scope": "spread", "pages": ["_", "row(S, col(S!, S))"]}"#);
    let slots = place(&l, &p, &t).unwrap();
    let r = slots[1].rect;
    // Top-right of the page: up and right into the bleed; its bottom stays on the gap.
    assert!((r.y + 5.0).abs() < 1e-6);
    assert!((r.x + r.w - (609.6 + 5.0)).abs() < 1e-6);
    assert!(r.y + r.h < slots[2].rect.y);
    assert!(!slots[0].bleeds && slots[1].bleeds && !slots[2].bleeds);
}

#[test]
fn fold_layouts_cross_the_fold() {
    let p = preset("sheet-12x36");
    let t = tokens_for("modern-bold", &p);
    let l = layout(r#"{"id": "a", "scope": "spread", "fold": true, "layout": "H!"}"#);
    let slots = place(&l, &p, &t).unwrap();
    near(slots[0].rect, [-5.0, -5.0, 914.4 + 10.0, 304.8 + 10.0]);
}

#[test]
fn scopes_follow_the_pages_of_a_spread() {
    let two = preset("square-12");
    let mut one = two.clone();
    one.pages_per_spread = 1;
    let t = tokens_for("editorial", &two);
    let page = layout(r#"{"id": "a", "scope": "page", "layout": "row(S, S)"}"#);
    let pair = layout(r#"{"id": "a", "scope": "spread", "pages": ["S", "S"]}"#);
    assert_eq!(page.scope, Scope::Page);
    assert!(place(&page, &two, &t).is_none());
    assert_eq!(place(&page, &one, &t).unwrap().len(), 2);
    assert!(place(&pair, &one, &t).is_none());
    assert_eq!(place(&pair, &two, &t).unwrap().len(), 2);
    let Parts::Whole(node) = &page.parts else {
        panic!("whole")
    };
    let right = place_page(node, 1, &two, &t);
    assert!(right.iter().all(|s| s.rect.x > 304.8));
}

#[test]
fn free_slots_scale_to_the_spread() {
    let p = preset("square-12");
    let t = tokens_for("editorial", &p);
    let l = layout(
        r#"{"id": "a", "scope": "spread", "fold": true, "free": [
            {"x": 0.1, "y": 0.1, "w": 0.3, "h": 0.5, "hero": true},
            {"x": -0.01, "y": 0.5, "w": 0.2, "h": 0.2}]}"#,
    );
    let slots = place(&l, &p, &t).unwrap();
    near(slots[0].rect, [60.96, 30.48, 182.88, 152.4]);
    assert_eq!(slots[0].role, Role::Hero);
    assert!(!slots[0].bleeds && slots[1].bleeds);
}

#[test]
fn signatures_and_usable_slots() {
    let slot = |w: f64, h: f64| SlotRect {
        role: Role::Normal,
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
        },
        bleeds: false,
    };
    assert_eq!(
        signature(&[slot(150.0, 100.0), slot(80.0, 120.0), slot(100.0, 100.0)]),
        "LPS"
    );
    assert!(usable(&[slot(150.0, 100.0)]));
    assert!(!usable(&[slot(19.0, 40.0)]), "too small");
    assert!(!usable(&[slot(40.0, 150.0)]), "too thin");
    assert!(!usable(&[slot(400.0, 60.0)]), "too wide");
}
