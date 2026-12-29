//! Makes the lab test package: one 12 × 36 in sheet and one 12 × 8 in print, each holding grey
//! and colour patches, shadow and highlight steps, text from 6 pt in the bundled fonts and Indian
//! scripts, fine lines, scale bars, a 16-bit gradient and a sharpness star. The sheet also marks
//! its bleed, trim, safe area and fold. Exported as the app exports (JPEG 95, sRGB) with a
//! README for ordering and checking the prints.
//!
//! `cargo run --release -p album-export --example lab_test -- <out folder> [dpi]`

use std::path::{Path, PathBuf};

use album_doc::{Album, Background, Size, Spread, album_from_json, builtin_presets};
use album_export::report::{Made, write_report};
use album_export::run::{Export, Limits, run};
use album_export::settings::{ExportSettings, FileKind};
use album_export::source::{Source, Sources};

mod card;
mod pictures;

use card::{CARD, sheet_spreads};
use pictures::{gradient, star};

/// Photo ids of the generated originals.
pub const GRADIENT: u32 = 1;
pub const STAR: u32 = 2;

fn album(name: &str, preset_id: &str, single: bool, dpi: u32) -> Album {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/render/album.json");
    let mut album = album_from_json(&std::fs::read(fixture).unwrap()).unwrap();
    album.name = name.into();
    album.preset = builtin_presets()
        .iter()
        .find(|p| p.id == preset_id)
        .expect("a built-in preset")
        .clone();
    if single {
        album.preset.id = "print-12x8".into();
        album.preset.name = "12 × 8 in print".into();
        album.preset.page = Size {
            w: CARD.0,
            h: CARD.1,
        };
        album.preset.pages_per_spread = 1;
        album.preset.bleed_mm = 0.0;
        album.preset.gutter_mm = 0.0;
    }
    album.preset.dpi = dpi;
    let elements = sheet_spreads(&album);
    album.spreads = vec![Spread {
        id: 1,
        background: Background::Color {
            color: "#FFFFFF".into(),
        },
        elements,
        template: None,
        chapter: None,
        design: None,
    }];
    album
}

struct Originals(PathBuf);

impl Sources for Originals {
    fn source(&self, photo: u32) -> Option<Source> {
        let name = match photo {
            GRADIENT => "gradient.png",
            STAR => "star.png",
            _ => return None,
        };
        Some(Source {
            path: self.0.join(name),
            orientation: 1,
        })
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first().map(PathBuf::from) else {
        eprintln!("usage: lab_test <out folder> [dpi]");
        std::process::exit(2);
    };
    let dpi: u32 = args
        .get(1)
        .map_or(300, |d| d.parse().expect("dpi is a number"));
    let work = std::env::temp_dir().join("pixalbum-lab-test-originals");
    std::fs::create_dir_all(&work).unwrap();
    gradient(&work.join("gradient.png"));
    star(&work.join("star.png"));
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    for (folder, name, preset, single) in [
        (
            "12x36 sheet",
            "PixAlbum lab test 12x36",
            "sheet-12x36",
            false,
        ),
        ("12x8 print", "PixAlbum lab test 12x8", "sheet-12x36", true),
    ] {
        let album = album(name, preset, single, dpi);
        let settings = ExportSettings {
            format: FileKind::Jpeg { quality: 95 },
            ..ExportSettings::for_album(&album)
        };
        let folder = out.join(folder);
        let export = Export {
            album: &album,
            settings: &settings,
            folder: &folder,
            sources: &Originals(work.clone()),
            fonts_dir: Some(&fonts),
            looks: &album_doc::Looks::builtin(),
            fonts: &album_doc::CustomFonts::bundled(),
            limits: Limits::default(),
        };
        let outcome = run(&export, &()).expect("export");
        let made = Made {
            app: "PixAlbum lab test",
            at_ms: album_doc::now_ms(),
        };
        write_report(&folder, &album, &settings, &outcome, &[], &made).expect("report");
        for (_, f) in &outcome.files {
            println!(
                "{}: {} x {} px, {:.1} MB",
                f.name,
                f.width,
                f.height,
                f.bytes as f64 / 1e6
            );
        }
    }
    std::fs::remove_dir_all(&work).unwrap();
}
