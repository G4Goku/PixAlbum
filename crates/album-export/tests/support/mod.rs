//! Fixtures shared by the export tests: the parity album, its photos and the bundled fonts.
#![allow(dead_code)]

pub mod pdfx;

use std::path::{Path, PathBuf};

use album_doc::{Album, album_from_json};
use album_export::source::{Source, Sources};
use album_render::Fonts;

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/render")
}

pub fn updating() -> bool {
    std::env::var_os("UPDATE_GOLDENS").is_some()
}

/// The parity album's two photos (ids 1 and 2).
pub struct Fixture;

impl Sources for Fixture {
    fn source(&self, photo: u32) -> Option<Source> {
        matches!(photo, 1 | 2).then(|| Source {
            path: fixtures().join(format!("photo-{photo}.png")),
            orientation: 1,
        })
    }
}

/// Any photos by id, from files.
pub struct Files(pub Vec<(u32, PathBuf)>);

impl Sources for Files {
    fn source(&self, photo: u32) -> Option<Source> {
        self.0
            .iter()
            .find(|(id, _)| *id == photo)
            .map(|(_, path)| Source {
                path: path.clone(),
                orientation: 1,
            })
    }
}

pub fn album() -> Album {
    album_from_json(&std::fs::read(fixtures().join("album.json")).unwrap()).unwrap()
}

pub fn fonts() -> Fonts {
    Fonts::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts")).unwrap()
}
