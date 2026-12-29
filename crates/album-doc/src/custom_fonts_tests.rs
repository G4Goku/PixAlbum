use super::*;
use crate::element::{Rect, TextBox};
use crate::sfnt::tests::bundled;
use crate::testing::album;
use crate::testkit::renamed_font;

const RECT: Rect = Rect {
    x: 10.0,
    y: 10.0,
    w: 100.0,
    h: 20.0,
};

fn font(family: &str, style: &str) -> Vec<u8> {
    let bits = (style.contains("Bold"), style.contains("Italic"));
    renamed_font(&bundled("lora/Lora-Regular.ttf"), family, style, bits)
}

struct Folders {
    _dir: tempfile::TempDir,
    app: PathBuf,
    project: PathBuf,
}

fn folders() -> Folders {
    let dir = tempfile::tempdir().unwrap();
    Folders {
        app: dir.path().join("app-fonts"),
        project: dir.path().join("Shoot.pxa"),
        _dir: dir,
    }
}

impl Folders {
    fn app(&self, id: &str, bytes: &[u8]) {
        write_atomic(&self.app.join(id), bytes).unwrap();
    }
    fn kept(&self, id: &str, bytes: &[u8]) {
        write_atomic(&self.project.join(FONTS_DIR).join(id), bytes).unwrap();
    }
    fn load(&self) -> CustomFonts {
        CustomFonts::load(Some(&self.project), &self.app)
    }
}

fn album_in(names: &[&str]) -> Album {
    let mut a = album(1);
    for name in names {
        let id = a.take_id();
        let text = Element::Text(TextBox::new(id, RECT, "Our day", name, 24.0));
        a.spreads[0].elements.push(text);
    }
    a
}

#[test]
fn files_of_one_family_are_one_entry_after_the_bundled_ones() {
    let f = folders();
    f.app("nila.ttf", &font("Nila", "Regular"));
    f.app("nila-bold.ttf", &font("Nila", "Bold"));
    f.app("asha-italic.ttf", &font("asha", "Italic"));
    f.app("lora.ttf", &font("Lora", "Regular"));
    f.app("notes.ttf", b"not a font");
    f.app("Nila Big.ttf", &font("Nila Big", "Regular"));
    let fonts = f.load();
    let own: Vec<_> = fonts.entries();
    assert_eq!(
        own.len(),
        2,
        "bundled names, broken files and odd file names are left out"
    );
    assert_eq!((own[0].family.as_str(), own[0].in_app), ("asha", true));
    assert_eq!(
        own[0].files,
        BTreeMap::from([("400".to_owned(), "asha-italic.ttf".to_owned())]),
        "its nearest style stands in"
    );
    assert_eq!(own[1].files["700"], "nila-bold.ttf");
    assert_eq!(
        fonts.path("nila.ttf"),
        Some(f.app.join("nila.ttf").as_path())
    );
    assert!(fonts.has("Nila") && fonts.has("Lora") && !fonts.has("Nila Big"));
    let c = fonts.catalog();
    assert_eq!(c.families.len(), crate::fonts().families.len() + 2);
    let (style, stack) = c.faces("Nila", 700, true);
    assert_eq!((style.key, stack[0]), ("700", "nila-bold.ttf"));
    assert_eq!(
        stack[1..],
        c.stack("Poppins")[1..]
            .iter()
            .copied()
            .chain(["Poppins"])
            .collect::<Vec<_>>()[..]
    );
    assert_eq!(c.faces("Lora", 700, false).1[0], "Lora");
    assert_eq!(c.faces("Gone", 400, false).1[0], "Poppins");
}

#[test]
fn a_projects_copy_goes_first_style_by_style() {
    let f = folders();
    f.app("nila-2.ttf", &font("Nila", "Regular"));
    f.app("nila-bold.ttf", &font("Nila", "Bold"));
    f.kept("nila-1.ttf", &font("Nila", "Regular"));
    f.kept("asha.ttf", &font("Asha", "Regular"));
    let own = f.load().entries();
    assert_eq!((own[0].family.as_str(), own[0].in_app), ("Asha", false));
    assert_eq!(own[1].files["400"], "nila-1.ttf");
    assert_eq!(own[1].files["700"], "nila-bold.ttf");
    let other = CustomFonts::load(None, &f.app).entries();
    assert_eq!(other.len(), 1);
    assert_eq!(other[0].files["400"], "nila-2.ttf");
}

#[test]
fn a_project_keeps_copies_of_the_fonts_its_album_uses() {
    let f = folders();
    f.app("nila.ttf", &font("Nila", "Regular"));
    f.app("asha.ttf", &font("Asha", "Regular"));
    keep_used_fonts(&f.project, &f.app, &album_in(&["Lora", "Gone"]));
    assert!(
        !f.project.join(FONTS_DIR).exists(),
        "nothing of its own to keep"
    );
    keep_used_fonts(&f.project, &f.app, &album_in(&["Nila", "Lora"]));
    let kept = families_in(&f.project.join(FONTS_DIR));
    assert_eq!(kept.keys().collect::<Vec<_>>(), ["Nila"]);
    f.app("nila-bold.ttf", &font("Nila", "Bold"));
    keep_used_fonts(&f.project, &f.app, &album_in(&["Nila"]));
    let kept = families_in(&f.project.join(FONTS_DIR));
    assert_eq!(kept["Nila"].len(), 2, "a style added later is copied too");
    std::fs::remove_dir_all(&f.app).unwrap();
    assert!(
        f.load().has("Nila"),
        "the project needs the app's folder no more"
    );
}

#[test]
fn an_album_loads_only_the_fonts_it_uses() {
    let f = folders();
    f.app("nila.ttf", &font("Nila", "Regular"));
    f.app("asha.ttf", &font("Asha", "Regular"));
    let fonts = f.load().for_album(&album_in(&["Nila"]));
    assert!(fonts.has("Nila") && fonts.has("Poppins") && !fonts.has("Asha"));
    assert!(fonts.path("nila.ttf").is_some() && fonts.path("asha.ttf").is_none());
}

#[test]
fn text_takes_any_font_name_that_could_be_one() {
    let check = |name: &str| Element::Text(TextBox::new(1, RECT, "Hi", name, 12.0)).check();
    assert!(check("Nila Light").is_ok() && check("നിള").is_ok());
    for bad in ["", "  ", "a\"b", "a\nb", &"n".repeat(101)] {
        assert!(check(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn font_ids_name_font_files_only() {
    assert!(is_font_id("nila-bold-00ff.ttf") && is_font_id("a.otf"));
    for bad in [
        "",
        ".ttf",
        "../a.ttf",
        "a/b.ttf",
        "A.ttf",
        "a.cube",
        "a.ttf.exe",
        "a b.ttf",
    ] {
        assert!(!is_font_id(bad), "{bad}");
    }
}
