use super::*;

/// A 2³ cube that inverts colours, with an optional title.
fn inverting(title: Option<&str>) -> String {
    let mut text = String::new();
    if let Some(t) = title {
        text.push_str(&format!("TITLE \"{t}\"\n"));
    }
    text.push_str("LUT_3D_SIZE 2\n");
    for b in [1.0, 0.0] {
        for g in [1.0, 0.0] {
            for r in [1.0, 0.0] {
                text.push_str(&format!("{r} {g} {b}\n"));
            }
        }
    }
    text
}

#[test]
fn ids_are_slugs_of_the_name_and_never_clash() {
    let none = |_: &str| false;
    assert_eq!(slug_id("Kodak Portra 400", none), "kodak-portra-400");
    assert_eq!(slug_id("  Teal & Orange!! ", none), "teal-orange");
    assert_eq!(slug_id("Café crème", none), "caf-cr-me");
    assert_eq!(slug_id("★★", none), "look");
    let builtin = |id: &str| builtin_lut(id).is_some();
    assert_eq!(slug_id("Sepia", builtin), "sepia-2");
    let taken = |id: &str| id == "sepia" || id == "sepia-2";
    assert_eq!(slug_id("sepia", taken), "sepia-3");
    let long = "x".repeat(100);
    let id = slug_id(&long, none);
    assert!(id.len() <= 56 && check_look_id(&id).is_ok());
}

#[test]
fn titles_come_from_the_header() {
    assert_eq!(
        cube_title(&inverting(Some("Night"))).as_deref(),
        Some("Night")
    );
    assert_eq!(cube_title(&inverting(None)), None);
    assert_eq!(cube_title("TITLE \"\"\nLUT_3D_SIZE 2"), None);
}

#[test]
fn a_folder_of_looks_lists_and_reads_after_the_built_ins() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.path().join(name), text).unwrap();
    write("night.cube", &inverting(Some("Night")));
    write("bare.cube", &inverting(None));
    write("broken.cube", "LUT_3D_SIZE 2\n0 0 0\n");
    write("Not An Id.cube", &inverting(None));
    write("sepia.cube", &inverting(None));
    write("notes.txt", "hello");
    let looks = Looks::load(dir.path());
    let project: Vec<(String, String)> = looks
        .project_entries()
        .into_iter()
        .map(|e| (e.id, e.name))
        .collect();
    assert_eq!(
        project,
        [
            ("bare".to_owned(), "bare".to_owned()),
            ("broken".to_owned(), "broken".to_owned()),
            ("night".to_owned(), "Night".to_owned()),
        ]
    );
    let entries = looks.entries();
    assert_eq!(entries.len(), 6 + 3);
    assert!(entries[..6].iter().all(|e| e.builtin));
    assert!(looks.has("night") && looks.has("sepia") && !looks.has("nope"));
    let night = looks.get("night").unwrap();
    assert_eq!(night.at(0, 0, 0), [1.0, 1.0, 1.0]);
    assert!(looks.get("broken").is_none(), "listed, but cannot be drawn");
    assert_eq!(
        looks.get("sepia"),
        builtin_lut("sepia"),
        "a built-in wins over a file"
    );
    assert!(
        Looks::load(&dir.path().join("missing"))
            .project_entries()
            .is_empty()
    );
}
