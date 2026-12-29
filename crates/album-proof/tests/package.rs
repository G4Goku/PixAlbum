//! A proof of the parity album: every page at the proof width, the flipbook naming each image,
//! the zip holding them all, and nothing left behind when it is stopped.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::Path;

use album_doc::{Album, album_from_json};
use album_proof::{Made, ProofError, ProofJob, ProofProgress, ProofRound, make, page_count};
use album_render::{Fonts, Image, Images, decode};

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

fn photos() -> Photos {
    let mut map = HashMap::new();
    for id in [1u32, 2] {
        let bytes = std::fs::read(fixtures().join(format!("photo-{id}.png"))).unwrap();
        map.insert(id, decode(&bytes).unwrap());
    }
    Photos(map)
}

fn fonts() -> Fonts {
    Fonts::load(&fixtures().join("../../assets/fonts")).unwrap()
}

/// Stops after `stop_after` pages.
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

fn run(base: &Path, album: &Album, round: u32, stop_after: usize) -> Result<Made, ProofError> {
    run_after(base, album, round, stop_after, None)
}

fn run_after(
    base: &Path,
    album: &Album,
    round: u32,
    stop_after: usize,
    previous: Option<&ProofRound>,
) -> Result<Made, ProofError> {
    let (photos, fonts) = (photos(), fonts());
    let job = ProofJob {
        album,
        images: &photos,
        fonts: &fonts,
        base,
        round,
        id: "0123456789abcdef",
        studio: Some("Studio Lumen"),
        at_ms: 1_767_000_000_000.0,
        previous,
    };
    make(
        &job,
        &Counter {
            done: Cell::new(0),
            stop_after,
        },
    )
}

#[test]
fn a_proof_holds_every_page_and_its_flipbook() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    let made = run(dir.path(), &album, 1, usize::MAX).unwrap();
    let count = page_count(&album);
    assert_eq!(
        count,
        album.spreads.len() + 1,
        "the parity album has a cover"
    );
    assert_eq!(made.pages.len(), count);
    assert_eq!(made.pages[0].spread, None);
    assert_eq!(made.pages[1].spread, Some(album.spreads[0].id));
    assert_eq!(made.folder.file_name().unwrap(), "Parity proof 1");

    let html = std::fs::read_to_string(made.folder.join("index.html")).unwrap();
    let mut names: Vec<String> = std::fs::read_dir(made.folder.join("spreads"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), count);
    assert_eq!(names[0], "01.jpg");
    assert!(names.contains(&"cover.jpg".to_owned()));
    for name in &names {
        assert!(
            html.contains(&format!("spreads/{name}")),
            "{name} is in the page"
        );
        let bytes = std::fs::read(made.folder.join("spreads").join(name)).unwrap();
        assert_eq!(decode(&bytes).unwrap().width(), 1600, "{name}");
    }
    let spread = decode(&std::fs::read(made.folder.join("spreads/01.jpg")).unwrap()).unwrap();
    let trim = album.preset.spread();
    assert_eq!(
        spread.height(),
        (trim.h * 1600.0 / trim.w).round() as i32,
        "trimmed, no bleed"
    );

    let zip = std::fs::read(&made.zip).unwrap();
    assert_eq!(made.zip.file_name().unwrap(), "Parity proof 1.zip");
    for name in names.iter().map(|n| format!("Parity proof 1/spreads/{n}")) {
        assert!(contains(&zip, name.as_bytes()), "{name} is in the zip");
    }
    assert!(contains(&zip, b"Parity proof 1/index.html"));
    let hidden: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with('.')
        })
        .collect();
    assert!(hidden.is_empty(), "no part files are left");
}

#[test]
fn the_next_proof_marks_what_changed() {
    let dir = tempfile::tempdir().unwrap();
    let mut album = album();
    album.spreads.truncate(3);
    let first = run(dir.path(), &album, 1, usize::MAX).unwrap();
    let html = std::fs::read_to_string(first.folder.join("index.html")).unwrap();
    assert!(!html.contains("\"since\":"), "nothing to compare with");
    let before = ProofRound {
        n: 1,
        id: "p1".into(),
        at_ms: 0.0,
        version: String::new(),
        folder: String::new(),
        zip: String::new(),
        pages: first.pages,
    };
    album.spreads[1].elements.pop();
    let mut added = album.spreads[2].clone();
    added.id = 9999;
    album.spreads.push(added);
    let second = run_after(dir.path(), &album, 2, usize::MAX, Some(&before)).unwrap();
    let html = std::fs::read_to_string(second.folder.join("index.html")).unwrap();
    assert!(
        html.contains("\"previous\":1"),
        "the earlier proof is named"
    );
    assert_eq!(html.matches("\"since\":\"changed\"").count(), 1);
    assert_eq!(html.matches("\"since\":\"new\"").count(), 1);
}

#[test]
fn a_taken_name_gets_a_number() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Parity proof 1")).unwrap();
    let mut album = album();
    album.spreads.truncate(1);
    let made = run(dir.path(), &album, 1, usize::MAX).unwrap();
    assert_eq!(made.folder.file_name().unwrap(), "Parity proof 1 (2)");
    assert_eq!(made.zip.file_name().unwrap(), "Parity proof 1 (2).zip");
}

#[test]
fn a_stopped_proof_leaves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let result = run(dir.path(), &album(), 1, 3);
    assert!(matches!(result, Err(ProofError::Cancelled)));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

mod carousel {
    use super::*;
    use album_proof::carousel::{CarouselJob, CarouselMade, make as make_carousel};

    fn run(
        base: &Path,
        album: &Album,
        spreads: &[usize],
        stop_after: usize,
    ) -> Result<CarouselMade, ProofError> {
        let (photos, fonts) = (photos(), fonts());
        let job = CarouselJob {
            album,
            images: &photos,
            fonts: &fonts,
            base,
            spreads,
            cover: true,
            band: [0xF7, 0xF1, 0xEB],
            studio: Some("Studio Lumen"),
        };
        let progress = Counter {
            done: Cell::new(0),
            stop_after,
        };
        make_carousel(&job, &progress)
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_carousel_is_numbered_slides_with_their_profile() {
        let dir = tempfile::tempdir().unwrap();
        let album = album();
        assert!(album.cover.is_some(), "the parity album has a cover");
        let made = run(dir.path(), &album, &[0, 1, 2], usize::MAX).unwrap();
        assert_eq!((made.slides, made.posts), (7, 1));
        assert_eq!(made.folder.file_name().unwrap(), "Parity carousel");
        let files = names(&made.folder);
        assert_eq!(
            files,
            (1..=7).map(|n| format!("{n:02}.jpg")).collect::<Vec<_>>()
        );
        let bytes = std::fs::read(made.folder.join("02.jpg")).unwrap();
        assert!(
            bytes.windows(11).any(|w| w == b"ICC_PROFILE"),
            "sRGB profile embedded"
        );
        let slide = decode(&bytes).unwrap();
        assert_eq!((slide.width(), slide.height()), (1080, 1350));

        let again = run(dir.path(), &album, &[0], usize::MAX).unwrap();
        assert_eq!(again.folder.file_name().unwrap(), "Parity carousel (2)");
        assert_eq!(again.slides, 3);
    }

    #[test]
    fn a_long_carousel_is_cut_into_posts() {
        let dir = tempfile::tempdir().unwrap();
        let album = album();
        let spreads: Vec<usize> = (0..12).collect();
        let made = run(dir.path(), &album, &spreads, usize::MAX).unwrap();
        assert_eq!((made.slides, made.posts), (25, 2));
        assert_eq!(names(&made.folder), ["post 1", "post 2"]);
        assert_eq!(names(&made.folder.join("post 1")).len(), 19);
        assert_eq!(names(&made.folder.join("post 2")).last().unwrap(), "06.jpg");
    }

    #[test]
    fn a_stopped_carousel_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let err = run(dir.path(), &album(), &[0, 1], 1).unwrap_err();
        assert!(matches!(err, ProofError::Cancelled));
        assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
    }
}
