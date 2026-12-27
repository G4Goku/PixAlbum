//! Export settings: what the files look like. Each album keeps its own in the project bundle
//! (`exports/<album id>.json`), outside undo; until then they come from the album's preset.

use std::path::{Path, PathBuf};

use album_doc::{Album, ColorSpace, FileFormat};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::Error;
use crate::encode::{Format, TiffCompression};
use crate::profiles::{ColorProfile, Intent, RgbSpace};
use crate::source::Depth;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FileKind {
    Jpeg {
        quality: u8,
    },
    Tiff {
        bits: u8,
        compression: TiffCompression,
    },
    Png {
        bits: u8,
    },
    /// PDF/X-4: one PDF for the album (and one for the cover), each page the spread or page as
    /// a JPEG at this quality.
    Pdf {
        quality: u8,
    },
}

/// The output colour profile: a built-in space, or a lab's own ICC file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ProfileChoice {
    Srgb,
    AdobeRgb,
    DisplayP3,
    Icc { path: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Split {
    /// One file per spread.
    Spreads,
    /// One file per page, cut at the fold.
    Pages,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportSettings {
    pub format: FileKind,
    pub profile: ProfileChoice,
    pub intent: Intent,
    pub dpi: u32,
    pub split: Split,
    /// File names: `{album}`, `{spread}`, `{page}` with an optional width (`{spread:02}`).
    pub naming: String,
    /// Also put every file in one zip.
    pub zip: bool,
    /// The ids of the spreads to export; empty for all.
    pub spreads: Vec<u32>,
    /// Also export the cover, when the album has one.
    #[serde(default = "yes")]
    pub cover: bool,
}

fn yes() -> bool {
    true
}

impl ExportSettings {
    /// What the album's preset asks for.
    pub fn for_album(album: &Album) -> Self {
        let p = &album.preset;
        Self {
            format: match p.file {
                FileFormat::Jpeg { quality } => FileKind::Jpeg { quality },
                FileFormat::Tiff => FileKind::Tiff {
                    bits: 8,
                    compression: TiffCompression::Lzw,
                },
                FileFormat::Pdf => FileKind::Pdf { quality: 95 },
            },
            profile: match p.color {
                ColorSpace::Srgb => ProfileChoice::Srgb,
                ColorSpace::AdobeRgb => ProfileChoice::AdobeRgb,
            },
            intent: Intent::Relative,
            dpi: p.dpi,
            split: Split::Spreads,
            naming: p.naming.clone(),
            zip: false,
            spreads: Vec::new(),
            cover: true,
        }
    }

    /// Rejects settings no export could follow.
    pub fn check(&self) -> Result<(), Error> {
        let bad = |what: &str| Err(Error::Settings(what.into()));
        match self.format {
            FileKind::Jpeg { quality } | FileKind::Pdf { quality }
                if !(50..=100).contains(&quality) =>
            {
                return bad("JPEG quality is 50 to 100");
            }
            FileKind::Tiff { bits, .. } | FileKind::Png { bits } if !matches!(bits, 8 | 16) => {
                return bad("files are 8 or 16 bits per channel");
            }
            _ => {}
        }
        if !(72..=1200).contains(&self.dpi) {
            return bad("resolution is 72 to 1,200 DPI");
        }
        if !(self.naming.contains("{spread") || self.naming.contains("{page")) {
            return bad("file names need {spread} or {page}, so each file gets its own name");
        }
        if let ProfileChoice::Icc { path } = &self.profile
            && path.trim().is_empty()
        {
            return bad("choose the lab's profile file");
        }
        Ok(())
    }

    /// Whether the export is a PDF (its pages are written as JPEG parts first).
    pub fn is_pdf(&self) -> bool {
        matches!(self.format, FileKind::Pdf { .. })
    }

    /// The encoder format and the depth the pixels are worked at (a PDF's pages are JPEGs).
    pub fn file(&self) -> (Format, Depth) {
        let depth = |bits| {
            if bits == 16 {
                Depth::Sixteen
            } else {
                Depth::Eight
            }
        };
        match self.format {
            FileKind::Jpeg { quality } | FileKind::Pdf { quality } => {
                (Format::Jpeg { quality }, Depth::Eight)
            }
            FileKind::Tiff { bits, compression } => (Format::Tiff { compression }, depth(bits)),
            FileKind::Png { bits } => (Format::Png, depth(bits)),
        }
    }

    /// The output profile; a lab's file is read now.
    pub fn output_profile(&self) -> Result<ColorProfile, Error> {
        Ok(match &self.profile {
            ProfileChoice::Srgb => RgbSpace::Srgb.profile(),
            ProfileChoice::AdobeRgb => RgbSpace::AdobeRgb.profile(),
            ProfileChoice::DisplayP3 => RgbSpace::DisplayP3.profile(),
            ProfileChoice::Icc { path } => {
                let bytes =
                    std::fs::read(path).map_err(|e| Error::Profile(format!("{path}: {e}")))?;
                ColorProfile::from_icc(bytes)?
            }
        })
    }

    /// Pixels per millimetre at the settings' DPI.
    pub fn px_per_mm(&self) -> f32 {
        self.dpi as f32 / 25.4
    }
}

fn settings_path(bundle_root: &Path, album_id: &str) -> PathBuf {
    bundle_root.join("exports").join(format!("{album_id}.json"))
}

/// The album's saved settings, or its preset's when none are saved or they no longer read.
pub fn load_settings(bundle_root: &Path, album: &Album) -> ExportSettings {
    std::fs::read(settings_path(bundle_root, &album.id))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<ExportSettings>(&bytes).ok())
        .filter(|s| s.check().is_ok())
        .unwrap_or_else(|| ExportSettings::for_album(album))
}

/// Saves the album's settings in the bundle, after checking them.
pub fn save_settings(
    bundle_root: &Path,
    album_id: &str,
    settings: &ExportSettings,
) -> Result<(), Error> {
    settings.check()?;
    let json = serde_json::to_vec_pretty(settings).map_err(|e| Error::Write(e.to_string()))?;
    album_doc::write_atomic(&settings_path(bundle_root, album_id), &json)
        .map_err(|e| Error::Write(e.to_string()))
}

#[cfg(test)]
mod tests {
    use album_doc::album_from_json;

    use super::*;

    fn album() -> Album {
        album_from_json(include_bytes!("../../../fixtures/render/album.json")).unwrap()
    }

    #[test]
    fn defaults_follow_the_preset() {
        let mut a = album();
        let s = ExportSettings::for_album(&a);
        assert_eq!(s.format, FileKind::Jpeg { quality: 98 });
        assert_eq!(
            (s.profile.clone(), s.dpi, s.naming.as_str()),
            (ProfileChoice::Srgb, 300, "{album}_{spread:02}")
        );
        assert_eq!(s.file(), (Format::Jpeg { quality: 98 }, Depth::Eight));
        a.preset.file = FileFormat::Tiff;
        a.preset.color = ColorSpace::AdobeRgb;
        let t = ExportSettings::for_album(&a);
        assert_eq!(
            t.format,
            FileKind::Tiff {
                bits: 8,
                compression: TiffCompression::Lzw
            }
        );
        assert_eq!(
            t.output_profile().unwrap().builtin(),
            Some(RgbSpace::AdobeRgb)
        );
        a.preset.file = FileFormat::Pdf;
        assert_eq!(
            ExportSettings::for_album(&a).format,
            FileKind::Pdf { quality: 95 }
        );
        assert!(ExportSettings::for_album(&a).is_pdf());
        assert_eq!(
            ExportSettings::for_album(&a).file(),
            (Format::Jpeg { quality: 95 }, Depth::Eight)
        );
    }

    #[test]
    fn check_rejects_impossible_settings() {
        let ok = ExportSettings::for_album(&album());
        assert!(ok.check().is_ok());
        let cases = [
            ExportSettings {
                format: FileKind::Jpeg { quality: 30 },
                ..ok.clone()
            },
            ExportSettings {
                format: FileKind::Pdf { quality: 101 },
                ..ok.clone()
            },
            ExportSettings {
                format: FileKind::Png { bits: 12 },
                ..ok.clone()
            },
            ExportSettings {
                dpi: 50,
                ..ok.clone()
            },
            ExportSettings {
                naming: "{album}".into(),
                ..ok.clone()
            },
            ExportSettings {
                profile: ProfileChoice::Icc { path: " ".into() },
                ..ok.clone()
            },
        ];
        for s in cases {
            assert!(matches!(s.check(), Err(Error::Settings(_))), "{s:?}");
        }
        let missing = ExportSettings {
            profile: ProfileChoice::Icc {
                path: "no/such/lab.icc".into(),
            },
            ..ok
        };
        assert!(matches!(missing.output_profile(), Err(Error::Profile(_))));
    }

    #[test]
    fn settings_are_saved_per_album_and_fall_back_to_the_preset() {
        let dir = tempfile::tempdir().unwrap();
        let a = album();
        assert_eq!(load_settings(dir.path(), &a), ExportSettings::for_album(&a));
        let mut s = ExportSettings::for_album(&a);
        s.format = FileKind::Tiff {
            bits: 16,
            compression: TiffCompression::Deflate,
        };
        s.split = Split::Pages;
        s.spreads = vec![3, 4];
        save_settings(dir.path(), &a.id, &s).unwrap();
        assert_eq!(load_settings(dir.path(), &a), s);
        assert!(
            save_settings(
                dir.path(),
                &a.id,
                &ExportSettings {
                    dpi: 10,
                    ..s.clone()
                }
            )
            .is_err()
        );
        assert_eq!(
            load_settings(dir.path(), &a),
            s,
            "a rejected save changes nothing"
        );
        std::fs::write(settings_path(dir.path(), &a.id), b"{ broken").unwrap();
        assert_eq!(load_settings(dir.path(), &a), ExportSettings::for_album(&a));
    }

    #[test]
    fn settings_serialise_for_the_app() {
        let s = ExportSettings::for_album(&album());
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(
            v["format"],
            serde_json::json!({"kind": "jpeg", "quality": 98})
        );
        assert_eq!(v["profile"], serde_json::json!({"kind": "srgb"}));
        assert_eq!(
            (v["intent"].as_str(), v["split"].as_str()),
            (Some("relative"), Some("spreads"))
        );
    }
}
