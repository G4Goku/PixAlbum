use std::path::PathBuf;

use super::*;
use crate::custom_fonts::{CustomFonts, keep_used_fonts};
use crate::edit::Edit;
use crate::element::{Element, Rect, TextBox};
use crate::model::NewAlbum;
use crate::preset::builtin_presets;
use crate::sfnt::tests::bundled;
use crate::testkit::renamed_font;

struct Setup {
    dir: tempfile::TempDir,
    app: PathBuf,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    Setup {
        app: dir.path().join("app/fonts"),
        dir,
    }
}

impl Setup {
    fn file(&self, name: &str, family: &str, style: &str) -> PathBuf {
        let bits = (style.contains("Bold"), style.contains("Italic"));
        let base = if style.contains("Bold") {
            "lora/Lora-Bold.ttf"
        } else {
            "lora/Lora-Regular.ttf"
        };
        self.write(name, &renamed_font(&bundled(base), family, style, bits))
    }
    fn write(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
    fn names(&self) -> Vec<String> {
        CustomFonts::load(None, &self.app)
            .entries()
            .into_iter()
            .map(|e| e.family)
            .collect()
    }
    fn count(&self) -> usize {
        std::fs::read_dir(&self.app).map_or(0, Iterator::count)
    }
}

const OPENS: fn(&[u8]) -> bool = |_| true;

#[test]
fn a_file_is_copied_and_never_changed() {
    let s = setup();
    let file = s.file("Nila Regular.TTF", "Nila", "Regular");
    let before = std::fs::read(&file).unwrap();
    let added = add_font(&s.app, &file, OPENS).unwrap();
    assert_eq!((added.family.as_str(), added.variable), ("Nila", false));
    add_font(&s.app, &file, OPENS).unwrap();
    assert_eq!(s.count(), 1, "the same file twice is one font");
    assert_eq!(std::fs::read(&file).unwrap(), before);
    add_font(&s.app, &s.file("b.ttf", "Nila", "Bold"), OPENS).unwrap();
    add_font(&s.app, &s.file("m.ttf", "നിള", "Regular"), OPENS).unwrap();
    assert_eq!(
        (s.names(), s.count()),
        (vec!["Nila".to_owned(), "നിള".to_owned()], 3)
    );
}

#[test]
fn a_newer_file_of_the_same_style_replaces_the_old_one() {
    let s = setup();
    add_font(&s.app, &s.file("1.ttf", "Nila", "Regular"), OPENS).unwrap();
    let old = CustomFonts::load(None, &s.app).entries()[0].files["400"].clone();
    let newer = renamed_font(
        &bundled("lora/Lora-Italic.ttf"),
        "Nila",
        "Regular",
        (false, false),
    );
    add_font(&s.app, &s.write("2.ttf", &newer), OPENS).unwrap();
    let now = CustomFonts::load(None, &s.app).entries()[0].files["400"].clone();
    assert_ne!(old, now);
    assert_eq!(s.count(), 1);
}

#[test]
fn files_that_cannot_be_used_are_refused_with_a_reason() {
    let s = setup();
    let why = |file: &Path, opens: fn(&[u8]) -> bool| {
        add_font(&s.app, file, opens).unwrap_err().to_string()
    };
    assert_eq!(
        why(&s.file("p.ttf", "Poppins", "Regular"), OPENS),
        "PixAlbum already has Poppins"
    );
    assert!(why(&s.write("a.txt", b"hello"), OPENS).contains("only .ttf and .otf"));
    assert!(why(&s.write("a.ttf", b"hello"), OPENS).contains("not a font"));
    assert!(why(&s.file("n.ttf", "Nila", "Regular"), |_| false).contains("damaged"));
    let big = std::fs::File::create(s.dir.path().join("big.ttf")).unwrap();
    big.set_len(MAX_FONT_BYTES + 1).unwrap();
    assert!(why(&s.dir.path().join("big.ttf"), OPENS).contains("31 MB"));
    assert_eq!(s.count(), 0);
}

#[test]
fn removing_a_font_leaves_it_to_the_albums_that_use_it() {
    let s = setup();
    add_font(&s.app, &s.file("n.ttf", "Nila", "Regular"), OPENS).unwrap();
    add_font(&s.app, &s.file("a.ttf", "Asha", "Regular"), OPENS).unwrap();
    let root = s.dir.path().join("Shoot.pxa");
    let store = AlbumStore::new(&root);
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "minimal-classic".into(),
        preset: builtin_presets()[3].clone(),
        spreads: 1,
    };
    let mut session = store.create(spec, 0.0).unwrap();
    let spread = session.album().spreads[0].id;
    let rect = Rect {
        x: 10.0,
        y: 10.0,
        w: 100.0,
        h: 20.0,
    };
    let text = Element::Text(TextBox::new(0, rect, "Our day", "Nila", 24.0));
    session
        .edit(
            &[Edit::AddElements {
                spread,
                elements: vec![text],
            }],
            None,
            1.0,
        )
        .unwrap();

    // Not saved yet: only the open album says so.
    let uses = remove_font(&s.app, Some(&root), "Nila", Some(session.album())).unwrap();
    assert_eq!(uses, ["Anu & Rahul"]);
    assert_eq!(s.names(), ["Asha"]);
    let here = CustomFonts::load(Some(&root), &s.app);
    assert!(here.has("Nila"), "the project keeps its copy");
    assert!(
        !here
            .entries()
            .iter()
            .any(|e| e.family == "Nila" && e.in_app)
    );

    let (album, history) = session.to_save();
    store.write(&album, &history).unwrap();
    keep_used_fonts(&root, &s.app, &album);
    assert_eq!(
        remove_font(&s.app, Some(&root), "Nila", None).unwrap(),
        ["Anu & Rahul"]
    );
    assert!(
        remove_font(&s.app, Some(&root), "Asha", None)
            .unwrap()
            .is_empty()
    );
    assert_eq!(s.names(), Vec::<String>::new());
    let e = remove_font(&s.app, Some(&root), "Asha", None).unwrap_err();
    assert!(e.to_string().contains("no added font"), "{e}");
}
