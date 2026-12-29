//! The export folder's manifest (`.pixalbum-export.json`): which spreads it holds, made from
//! what, and the files each became. An export reuses a spread whose key and files are
//! unchanged, so a cancelled or repeated export picks up where it left off.

use std::collections::BTreeMap;
use std::path::Path;

use album_doc::{Album, CustomFonts, Element, Looks, builtin_lut};
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::settings::ExportSettings;

pub const MANIFEST: &str = ".pixalbum-export.json";

/// Bump when the pipeline would draw the same spread differently, so old files are redone.
/// 2: both pages of a two-page spread are the same width.
const PIPELINE: u32 = 2;

/// One file the export wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub blake3: String,
    /// A PDF's page count; None for image files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
}

/// A photo as printed on a spread.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintedPhoto {
    /// The frame's element id; None for the background.
    pub frame: Option<u32>,
    pub photo: u32,
    pub ppi: f64,
}

/// What one spread became.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpreadDone {
    pub key: String,
    pub files: Vec<FileEntry>,
    pub photos: Vec<PrintedPhoto>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub album: String,
    /// By spread id.
    pub spreads: BTreeMap<u32, SpreadDone>,
    /// The zip, when one was made.
    pub zip: Option<FileEntry>,
    /// A PDF export's PDFs (its spreads hold the page parts).
    #[serde(default)]
    pub pdfs: Vec<crate::run_pdf::PdfDone>,
}

impl Manifest {
    /// The folder's manifest, if it has one that reads.
    pub fn load(folder: &Path) -> Option<Self> {
        let bytes = std::fs::read(folder.join(MANIFEST)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn save(&self, folder: &Path) -> Result<(), Error> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| Error::Write(e.to_string()))?;
        album_doc::write_atomic(&folder.join(MANIFEST), &json)
            .map_err(|e| Error::Write(format!("{MANIFEST}: {e}")))
    }

    /// The spread's earlier result, if `key` matches and its files are all still there.
    pub fn reusable(&self, folder: &Path, spread: u32, key: &str) -> Option<&SpreadDone> {
        let done = self.spreads.get(&spread).filter(|d| d.key == key)?;
        done.files
            .iter()
            .all(|f| still_there(folder, f))
            .then_some(done)
    }
}

/// The file is where the export left it, at the same length.
pub fn still_there(folder: &Path, f: &FileEntry) -> bool {
    std::fs::metadata(folder.join(&f.name)).is_ok_and(|m| m.is_file() && m.len() == f.bytes)
}

/// What a spread's files depend on: the pipeline, the spread itself (photos by fingerprint),
/// the preset, the album's name and the spread's place (both in file names), and every
/// setting but the spread selection and the zip.
pub fn spread_key(
    album: &Album,
    index: usize,
    settings: &ExportSettings,
    looks: &Looks,
    fonts: &CustomFonts,
) -> String {
    let file_settings = ExportSettings {
        spreads: Vec::new(),
        zip: false,
        cover: true,
        ..settings.clone()
    };
    let lab_profile = match &settings.profile {
        crate::settings::ProfileChoice::Icc { path } => std::fs::read(path)
            .map(|b| blake3::hash(&b).to_hex().to_string())
            .ok(),
        _ => None,
    };
    let mut what = serde_json::json!({
        "pipeline": PIPELINE,
        "spread": album.spreads.get(index),
        "index": index,
        "album": album.name,
        "preset": album.preset,
        "settings": file_settings,
        "labProfile": lab_profile,
        "looks": project_looks(album, index, looks),
    });
    // Only where there are some, so that other spreads keep the keys they had.
    let own = own_fonts(album, index, fonts);
    if !own.is_empty() {
        what["fonts"] = serde_json::json!(own);
    }
    blake3::hash(what.to_string().as_bytes())
        .to_hex()
        .to_string()
}

/// The project looks spread `index` uses, each with a hash of its colours (or null when it
/// cannot be read): a file imported again under the same id draws the spread again.
fn project_looks(album: &Album, index: usize, looks: &Looks) -> BTreeMap<String, Option<String>> {
    let mut out = BTreeMap::new();
    let frames = album
        .spreads
        .get(index)
        .into_iter()
        .flat_map(|s| &s.elements);
    for e in frames {
        let Element::Photo(f) = e else { continue };
        let Some(id) = f.adjust.as_ref().and_then(|a| a.active_look()) else {
            continue;
        };
        if builtin_lut(id).is_some() || out.contains_key(id) {
            continue;
        }
        let hash = looks.get(id).map(|lut| {
            let bytes: Vec<u8> = lut.rgb.iter().flat_map(|v| v.to_le_bytes()).collect();
            blake3::hash(&bytes).to_hex().to_string()
        });
        out.insert(id.to_owned(), hash);
    }
    out
}

/// The own fonts spread `index` names, each with its files (named by their content), or null when
/// it is missing.
fn own_fonts<'a>(
    album: &'a Album,
    index: usize,
    fonts: &'a CustomFonts,
) -> BTreeMap<&'a str, Option<&'a BTreeMap<String, String>>> {
    let elements = album
        .spreads
        .get(index)
        .into_iter()
        .flat_map(|s| &s.elements);
    elements
        .filter_map(|e| match e {
            Element::Text(t) if t.prints() => Some(t.font.as_str()),
            _ => None,
        })
        .filter_map(|name| match fonts.catalog().family(name) {
            Some(f) if f.is_own() => Some((name, Some(&f.files))),
            Some(_) => None,
            None => Some((name, None)),
        })
        .collect()
}

/// Checksums a written file.
pub fn checksum(path: &Path) -> Result<String, Error> {
    let file =
        std::fs::File::open(path).map_err(|e| Error::Write(format!("{}: {e}", path.display())))?;
    let mut hasher = blake3::Hasher::new();
    hasher
        .update_reader(file)
        .map_err(|e| Error::Write(format!("{}: {e}", path.display())))?;
    Ok(hasher.finalize().to_hex().to_string())
}

#[cfg(test)]
mod tests {
    use album_doc::album_from_json;

    use super::*;

    fn album() -> Album {
        album_from_json(include_bytes!("../../../fixtures/render/album.json")).unwrap()
    }

    #[test]
    fn keys_change_with_what_the_files_show() {
        let a = album();
        let s = ExportSettings::for_album(&a);
        let key = spread_key(
            &a,
            2,
            &s,
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled(),
        );
        assert_eq!(
            key,
            spread_key(
                &a,
                2,
                &s,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            )
        );
        assert_ne!(
            key,
            spread_key(
                &a,
                3,
                &s,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            )
        );
        let picked = ExportSettings {
            spreads: vec![1],
            zip: true,
            ..s.clone()
        };
        assert_eq!(
            key,
            spread_key(
                &a,
                2,
                &picked,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            ),
            "selection and zip do not change a spread"
        );
        assert_ne!(
            key,
            spread_key(
                &a,
                2,
                &ExportSettings {
                    dpi: 240,
                    ..s.clone()
                },
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            )
        );
        let mut renamed = a.clone();
        renamed.name = "Other".into();
        assert_ne!(
            key,
            spread_key(
                &renamed,
                2,
                &s,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            )
        );
        let mut edited = a.clone();
        edited.spreads[2].elements.pop();
        assert_ne!(
            key,
            spread_key(
                &edited,
                2,
                &s,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            )
        );
        assert_eq!(
            spread_key(
                &edited,
                3,
                &s,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            ),
            spread_key(
                &a,
                3,
                &s,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            ),
            "other spreads keep theirs"
        );
    }

    #[test]
    fn a_project_look_imported_again_changes_the_key() {
        let cube = |v: f32| format!("LUT_3D_SIZE 2\n{}", format!("{v} {v} {v}\n").repeat(8));
        let (one, two) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::write(one.path().join("night.cube"), cube(0.2)).unwrap();
        std::fs::write(two.path().join("night.cube"), cube(0.4)).unwrap();
        let (one, two) = (Looks::load(one.path()), Looks::load(two.path()));
        let mut a = album();
        let s = ExportSettings::for_album(&a);
        let Element::Photo(f) = &mut a.spreads[15].elements[0] else {
            panic!("a photo frame")
        };
        f.adjust.as_mut().unwrap().look = Some("night".into());
        let key = spread_key(&a, 15, &s, &one, &album_doc::CustomFonts::bundled());
        assert_eq!(
            key,
            spread_key(&a, 15, &s, &one, &album_doc::CustomFonts::bundled())
        );
        assert_ne!(
            key,
            spread_key(&a, 15, &s, &two, &album_doc::CustomFonts::bundled()),
            "other colours"
        );
        assert_ne!(
            key,
            spread_key(
                &a,
                15,
                &s,
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            ),
            "gone"
        );
        assert_eq!(
            spread_key(&a, 14, &s, &one, &album_doc::CustomFonts::bundled()),
            spread_key(&a, 14, &s, &two, &album_doc::CustomFonts::bundled()),
            "spreads without it keep theirs"
        );
    }

    #[test]
    fn a_spread_is_reused_only_with_its_key_and_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.jpg"), b"12345").unwrap();
        let f = FileEntry {
            name: "a.jpg".into(),
            width: 1,
            height: 1,
            bytes: 5,
            blake3: checksum(&dir.path().join("a.jpg")).unwrap(),
            pages: None,
        };
        assert_eq!(f.blake3, blake3::hash(b"12345").to_hex().to_string());
        let mut m = Manifest {
            album: "x".into(),
            ..Manifest::default()
        };
        m.spreads.insert(
            7,
            SpreadDone {
                key: "k".into(),
                files: vec![f],
                photos: vec![],
            },
        );
        m.save(dir.path()).unwrap();
        let m = Manifest::load(dir.path()).unwrap();
        assert!(m.reusable(dir.path(), 7, "k").is_some());
        assert!(m.reusable(dir.path(), 7, "other").is_none());
        assert!(m.reusable(dir.path(), 8, "k").is_none());
        std::fs::write(dir.path().join("a.jpg"), b"1234").unwrap();
        assert!(
            m.reusable(dir.path(), 7, "k").is_none(),
            "a changed file is redone"
        );
    }

    #[test]
    fn an_own_font_counts_in_the_spreads_that_use_it() {
        use album_doc::{CustomFonts, testkit::renamed_font};
        let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/lora/");
        let file = std::fs::read(format!("{assets}Lora-Regular.ttf")).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let named = |id: &str| {
            let _ = std::fs::remove_file(dir.path().join("nila-1.ttf"));
            let font = renamed_font(&file, "Nila", "Regular", (false, false));
            std::fs::write(dir.path().join(id), font).unwrap();
            CustomFonts::load(None, dir.path())
        };
        let (one, two) = (named("nila-1.ttf"), named("nila-2.ttf"));
        let mut a = album();
        let s = ExportSettings::for_album(&a);
        let key = |a: &Album, i: usize, fonts: &CustomFonts| {
            spread_key(a, i, &s, &Looks::builtin(), fonts)
        };
        let none = CustomFonts::bundled();
        assert_eq!(key(&a, 9, &none), key(&a, 9, &one), "bundled fonts only");
        let Some(Element::Text(t)) = a.spreads[9]
            .elements
            .iter_mut()
            .find(|e| matches!(e, Element::Text(_)))
        else {
            panic!("a text box")
        };
        t.font = "Nila".into();
        assert_ne!(key(&a, 9, &one), key(&a, 9, &two), "another file");
        assert_ne!(
            key(&a, 9, &one),
            key(&a, 9, &none),
            "added after an export without it"
        );
        assert_eq!(key(&a, 10, &one), key(&a, 10, &two));
    }
}
