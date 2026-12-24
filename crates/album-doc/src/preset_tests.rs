use std::collections::HashSet;

use super::*;

fn find(id: &str) -> Preset {
    builtin_presets()
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .unwrap_or_else(|| panic!("built-in preset {id}"))
}

#[test]
fn builtins_load_and_pass_their_checks() {
    let all = builtin_presets();
    assert!(all.len() >= 20, "{} built-ins", all.len());
    let ids: HashSet<_> = all.iter().map(|p| &p.id).collect();
    assert_eq!(ids.len(), all.len(), "ids are unique");
    for p in all {
        p.check().unwrap_or_else(|e| panic!("{}: {e}", p.id));
        assert_ne!(p.group, PresetGroup::Custom, "{} is not custom", p.id);
    }
    for group in [
        PresetGroup::Square,
        PresetGroup::Portrait,
        PresetGroup::Landscape,
        PresetGroup::Paper,
        PresetGroup::Sheet,
        PresetGroup::Magazine,
    ] {
        assert!(
            all.iter().any(|p| p.group == group),
            "{group:?} has presets"
        );
    }
}

#[test]
fn square_book_geometry() {
    let p = find("square-12");
    assert_eq!(p.page, Size { w: 304.8, h: 304.8 });
    assert_eq!(p.spread(), Size { w: 609.6, h: 304.8 });
    assert_eq!(p.spread_with_bleed(), Size { w: 619.6, h: 314.8 });
    assert_eq!(p.fold_x(), Some(304.8));
    assert_eq!(p.pixels(), (7318, 3718));
}

#[test]
fn indian_sheet_folds_into_two_pages() {
    let p = find("sheet-12x36");
    assert_eq!(p.binding, Binding::Sheet);
    // A 36 × 12 in sheet: two 18 × 12 in pages.
    assert_eq!(p.spread(), Size { w: 914.4, h: 304.8 });
    assert_eq!(p.fold_x(), Some(457.2));
}

#[test]
fn single_page_spreads_have_no_fold() {
    let p = Preset {
        pages_per_spread: 1,
        ..find("a4-portrait")
    };
    assert_eq!(p.spread(), p.page);
    assert_eq!(p.fold_x(), None);
}

#[test]
fn check_rejects_impossible_settings() {
    let ok = find("square-10");
    let cases: Vec<(Preset, &str)> = vec![
        (
            Preset {
                page: Size { w: 10.0, h: 254.0 },
                ..ok.clone()
            },
            "25 to 1,500 mm",
        ),
        (
            Preset {
                pages_per_spread: 3,
                ..ok.clone()
            },
            "1 or 2 pages",
        ),
        (
            Preset {
                bleed_mm: 40.0,
                ..ok.clone()
            },
            "bleed",
        ),
        (
            Preset {
                gutter_mm: 200.0,
                ..ok.clone()
            },
            "room on the page",
        ),
        (
            Preset {
                dpi: 20,
                ..ok.clone()
            },
            "DPI",
        ),
        (
            Preset {
                file: FileFormat::Jpeg { quality: 40 },
                ..ok.clone()
            },
            "quality",
        ),
        (
            Preset {
                naming: "{album}".into(),
                ..ok.clone()
            },
            "{spread}",
        ),
        (
            Preset {
                min_spreads: Some(30),
                max_spreads: Some(20),
                ..ok.clone()
            },
            "spread limits",
        ),
        (
            Preset {
                max_spreads: Some(0),
                ..ok.clone()
            },
            "spread limits",
        ),
        (
            Preset {
                name: " ".into(),
                ..ok.clone()
            },
            "a name",
        ),
        (
            Preset {
                page: Size {
                    w: f64::NAN,
                    h: 254.0,
                },
                ..ok.clone()
            },
            "25 to 1,500 mm",
        ),
    ];
    for (preset, expected) in cases {
        let err = preset.check().expect_err(expected).to_string();
        assert!(err.contains(expected), "{err:?} mentions {expected:?}");
    }
}

#[test]
fn built_in_presets_set_no_spread_limits() {
    assert!(
        builtin_presets()
            .iter()
            .all(|p| p.min_spreads.is_none() && p.max_spreads.is_none())
    );
    let json = serde_json::to_string(&find("square-10")).unwrap();
    assert!(
        !json.contains("Spreads"),
        "unset limits are left out of saved presets"
    );
}
