//! Contact-sheet PDFs of the parity album and of photos, read back with lopdf: page sizes,
//! names as text, pictures as JPEGs, and nothing left behind when stopped.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::Path;

use album_doc::{Album, album_from_json};
use album_proof::contact::{ContactJob, ContactMade, Contents, Density, make};
use album_proof::{ProofError, ProofProgress};
use album_render::{Fonts, Image, Images, Paper, decode};
use lopdf::Document;

struct Photos(HashMap<u32, Image>);

impl Images for Photos {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn fixtures() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/render"
    ))
}

fn album() -> Album {
    album_from_json(&std::fs::read(fixtures().join("album.json")).unwrap()).unwrap()
}

/// Stops after `stop_after` pictures.
struct Counter {
    done: Cell<usize>,
    stop_after: usize,
}

impl ProofProgress for Counter {
    fn cancelled(&self) -> bool {
        self.done.get() >= self.stop_after
    }
    fn page_done(&self) {
        self.done.set(self.done.get() + 1);
    }
}

fn run(
    base: &Path,
    of: Contents,
    paper: Paper,
    density: Density,
    stop_after: usize,
) -> Result<ContactMade, ProofError> {
    let mut map = HashMap::new();
    for id in [1u32, 2] {
        let bytes = std::fs::read(fixtures().join(format!("photo-{id}.png"))).unwrap();
        map.insert(id, decode(&bytes).unwrap());
    }
    let count = of.count();
    let job = ContactJob {
        of,
        title: "Meera & Arjun",
        images: &Photos(map),
        fonts: &Fonts::load(&fixtures().join("../../assets/fonts")).unwrap(),
        base,
        paper,
        density,
        studio: Some("Studio Lumen"),
    };
    let progress = Counter {
        done: Cell::new(0),
        stop_after,
    };
    let made = make(&job, &progress)?;
    assert_eq!(progress.done.get(), count, "one step a picture");
    Ok(made)
}

/// Each page's width and height in whole millimetres.
fn sizes(pdf: &Document) -> Vec<(i32, i32)> {
    pdf.get_pages()
        .values()
        .map(|&id| {
            let page = pdf.get_dictionary(id).unwrap();
            let sides: Vec<f32> = page
                .get(b"MediaBox")
                .and_then(|b| b.as_array())
                .unwrap()
                .iter()
                .map(|n| n.as_float().unwrap() * 25.4 / 72.0)
                .collect();
            (sides[2].round() as i32, sides[3].round() as i32)
        })
        .collect()
}

/// How many pictures the file holds; each must be a JPEG.
fn jpegs(pdf: &Document) -> usize {
    pdf.objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .filter(|s| s.dict.get(b"Subtype").and_then(|t| t.as_name()).ok() == Some(b"Image"))
        .map(|s| {
            assert_eq!(
                s.dict.get(b"Filter").unwrap().as_name().unwrap(),
                b"DCTDecode"
            )
        })
        .count()
}

#[test]
fn spreads_go_on_a4_and_a3_with_the_cover_first() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    assert!(album.cover.is_some(), "the parity album has a cover");
    let all: Vec<usize> = (0..12).collect();
    let of = |cover, proof, spreads| Contents::Spreads {
        album: &album,
        spreads,
        cover,
        proof,
    };
    let made = run(
        dir.path(),
        of(true, false, &all),
        Paper::A4,
        Density::Medium,
        usize::MAX,
    )
    .unwrap();
    assert_eq!(
        made.file.file_name().unwrap(),
        "Meera & Arjun contact sheet.pdf"
    );
    let pdf = Document::load(&made.file).unwrap();
    assert_eq!(pdf.get_pages().len(), made.pages);
    assert!(made.pages >= 2);
    assert!(sizes(&pdf).iter().all(|&s| s == (210, 297)));
    assert_eq!(jpegs(&pdf), 13);
    let first = pdf.extract_text(&[1]).unwrap();
    for words in ["Meera & Arjun", "Cover", "Spread 1", "Studio Lumen"] {
        assert!(first.contains(words), "{words:?} in {first:?}");
    }

    let made = run(
        dir.path(),
        of(false, true, &all[1..3]),
        Paper::A3,
        Density::Large,
        usize::MAX,
    )
    .unwrap();
    assert_eq!(
        made.file.file_name().unwrap(),
        "Meera & Arjun contact sheet (2).pdf"
    );
    let pdf = Document::load(&made.file).unwrap();
    assert_eq!(made.pages, 1);
    assert!(matches!(sizes(&pdf)[0], (297, 420) | (420, 297)));
}

#[test]
fn photos_keep_their_names_even_without_a_preview() {
    let dir = tempfile::tempdir().unwrap();
    let photos: Vec<(u32, String)> = (0..30)
        .map(|i| {
            (
                if i == 7 { 9 } else { 1 + i % 2 },
                format!("IMG_{i:04}.jpg"),
            )
        })
        .collect();
    let made = run(
        dir.path(),
        Contents::Photos(&photos),
        Paper::A4,
        Density::Medium,
        usize::MAX,
    )
    .unwrap();
    assert_eq!(made.without_preview, [9]);
    let pdf = Document::load(&made.file).unwrap();
    let pages: Vec<u32> = (1..=made.pages as u32).collect();
    let text = pdf.extract_text(&pages).unwrap();
    for (_, name) in &photos {
        assert!(text.contains(name.as_str()), "{name} in {text:?}");
    }
}

#[test]
fn a_stopped_sheet_leaves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let photos = vec![(1, "a.jpg".to_owned()), (2, "b.jpg".to_owned())];
    let of = Contents::Photos(&photos);
    let err = run(dir.path(), of, Paper::A4, Density::Large, 1).unwrap_err();
    assert!(matches!(err, ProofError::Cancelled));
    assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
}
