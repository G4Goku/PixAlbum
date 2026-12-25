use album_doc::{AlbumStore, album_from_json};

use super::*;

/// A 2³ cube that inverts colours, with an optional title.
fn inverting(title: Option<&str>) -> String {
    let mut text = String::new();
    if let Some(t) = title {
        text.push_str(&format!("TITLE \"{t}\"\n"));
    }
    text.push_str("# made for a test\nLUT_3D_SIZE 2\n");
    for b in [1.0, 0.0] {
        for g in [1.0, 0.0] {
            for r in [1.0, 0.0] {
                text.push_str(&format!("{r} {g} {b}\n"));
            }
        }
    }
    text
}

struct Setup {
    _dir: tempfile::TempDir,
    root: std::path::PathBuf,
    files: std::path::PathBuf,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("Project.pxa");
    let files = dir.path().join("downloads");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&files).unwrap();
    Setup {
        _dir: dir,
        root,
        files,
    }
}

impl Setup {
    fn file(&self, name: &str, text: &str) -> std::path::PathBuf {
        let path = self.files.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }
}

#[test]
fn an_import_copies_the_file_under_an_id_from_its_name() {
    let s = setup();
    let source = s.file("Kodak Portra 400.cube", &inverting(None));
    let entry = import_look(&s.root, &source).unwrap();
    assert_eq!(
        (entry.id.as_str(), entry.name.as_str(), entry.builtin),
        ("kodak-portra-400", "Kodak Portra 400", false)
    );
    let stored = std::fs::read_to_string(s.root.join("looks/kodak-portra-400.cube")).unwrap();
    assert_eq!(
        stored,
        format!("TITLE \"Kodak Portra 400\"\n{}", inverting(None))
    );
    assert_eq!(
        std::fs::read_to_string(&source).unwrap(),
        inverting(None),
        "the chosen file is only read"
    );
    let again = import_look(&s.root, &source).unwrap();
    assert_eq!(again.id, "kodak-portra-400-2");
    let titled = import_look(
        &s.root,
        &s.file("sepia.cube", &inverting(Some("Blue night"))),
    )
    .unwrap();
    assert_eq!(
        (titled.id.as_str(), titled.name.as_str()),
        ("sepia-2", "Blue night")
    );
    let looks = project_looks(&s.root);
    let names: Vec<String> = looks
        .project_entries()
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert_eq!(
        names,
        ["Blue night", "Kodak Portra 400", "Kodak Portra 400"]
    );
    assert_eq!(looks.get("sepia-2").unwrap().at(0, 0, 0), [1.0, 1.0, 1.0]);
}

#[test]
fn files_that_are_not_looks_are_refused_with_the_reason() {
    let s = setup();
    let e = import_look(&s.root, &s.file("short.cube", "LUT_3D_SIZE 2\n0 0 0\n")).unwrap_err();
    assert!(e.to_string().contains("A 2³ LUT has 8 colours"), "{e}");
    let e = import_look(&s.root, &s.file("one.cube", "LUT_1D_SIZE 4\n")).unwrap_err();
    assert!(e.to_string().contains("1D LUTs"), "{e}");
    let binary = s.files.join("photo.cube");
    std::fs::write(&binary, [0xFF, 0xD8, 0xFF, 0x00]).unwrap();
    let e = import_look(&s.root, &binary).unwrap_err();
    assert!(e.to_string().contains("not text"), "{e}");
    let big = s.files.join("big.cube");
    let f = std::fs::File::create(&big).unwrap();
    f.set_len(MAX_LOOK_BYTES + 1).unwrap();
    let e = import_look(&s.root, &big).unwrap_err();
    assert!(e.to_string().contains("up to 16 MB"), "{e}");
    assert!(project_looks(&s.root).project_entries().is_empty());
}

#[test]
fn a_look_in_use_is_not_removed() {
    let s = setup();
    let night = import_look(&s.root, &s.file("Night.cube", &inverting(None))).unwrap();
    let mut album = album_from_json(include_bytes!("../../../fixtures/render/album.json")).unwrap();
    album.name = "Wedding".into();
    let Element::Photo(f) = &mut album.spreads[15].elements[0] else {
        panic!("a photo frame")
    };
    f.adjust.as_mut().unwrap().look = Some("night".into());
    let saved = AlbumStore::new(&s.root).add(album, 1.0).unwrap();
    let e = remove_look(&s.root, &night.id, None).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Night is on 1 photo in Wedding. Take the look off them first."
    );
    // The album open in the editor, with the look taken off but not saved yet.
    let mut open = saved.album().clone();
    let Element::Photo(f) = &mut open.spreads[15].elements[0] else {
        panic!("a photo frame")
    };
    f.adjust.as_mut().unwrap().look = None;
    assert_eq!(look_uses(&s.root, "night", Some(&open)).unwrap(), vec![]);
    remove_look(&s.root, &night.id, Some(&open)).unwrap();
    assert!(!s.root.join("looks/night.cube").exists());
    let e = remove_look(&s.root, "night", None).unwrap_err();
    assert!(e.to_string().contains("no look"), "{e}");
    assert!(
        remove_look(&s.root, "sepia", None).is_err(),
        "built-ins stay"
    );
}
