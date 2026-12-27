//! What Claude's `deliver` tool asks of the app: the albums, and a preflight or an export with
//! an album's saved export settings, over all spreads or the numbers given.

use album_core::Error;
use album_doc::Album;
use album_export::encode::TiffCompression;
use album_export::preflight::{Issue, Level};
use album_export::settings::{ExportSettings, FileKind, ProfileChoice, Split, load_settings};
use album_mcp::{AlbumBrief, Checked, Finding, Started};
use tauri::AppHandle;

use crate::commands::albums::project_store;
use crate::commands::export::{album_now, issues, project_of, start};
use crate::state::AppState;

pub fn albums(state: &AppState) -> Result<Vec<AlbumBrief>, Error> {
    let open = state.album().as_ref().map(|o| {
        let album = o.session.album();
        (album.id.clone(), album.spreads.len() as u32)
    });
    let list = project_store(state, "export")?.list()?;
    Ok(list
        .into_iter()
        .map(|a| {
            let now = open.as_ref().filter(|(id, _)| *id == a.id);
            AlbumBrief {
                spreads: now.map_or(a.spreads, |(_, n)| *n),
                open: now.is_some(),
                id: a.id,
                name: a.name,
            }
        })
        .collect())
}

pub fn preflight(state: &AppState, album: &str, numbers: &[u32]) -> Result<Checked, Error> {
    let (album, settings) = settings_for(state, album, numbers)?;
    let (found, _) = issues(state, &album, &settings)?;
    Ok(Checked {
        settings: describe(&settings),
        findings: found.iter().map(finding).collect(),
    })
}

pub fn export(
    app: &AppHandle,
    state: &AppState,
    album: &str,
    numbers: &[u32],
    dest: Option<&str>,
) -> Result<Started, Error> {
    let (album, settings) = settings_for(state, album, numbers)?;
    let started = start(
        app,
        state,
        &album.id,
        settings,
        dest.map(str::to_owned),
        false,
    )?;
    Ok(Started {
        job: started.job,
        folder: started.folder,
    })
}

/// The album and its saved settings, for the spread numbers given (none: all spreads).
fn settings_for(
    state: &AppState,
    album: &str,
    numbers: &[u32],
) -> Result<(Album, ExportSettings), Error> {
    let (root, _) = project_of(state)?;
    let album = album_now(state, album)?;
    let mut settings = load_settings(&root, &album);
    settings.spreads = numbers
        .iter()
        .map(|&n| {
            n.checked_sub(1)
                .and_then(|i| album.spreads.get(i as usize))
                .map(|s| s.id)
                .ok_or_else(|| {
                    Error::InvalidInput(format!(
                        "Spreads are 1 to {}; {n} is not one.",
                        album.spreads.len()
                    ))
                })
        })
        .collect::<Result<_, _>>()?;
    Ok((album, settings))
}

fn finding(issue: &Issue) -> Finding {
    Finding {
        error: issue.level == Level::Error,
        spread: issue.spread.map(|s| s + 1),
        photo: issue.photo.map(i64::from),
        problem: issue.problem.brief(),
    }
}

/// "300 dpi, JPEG 95, sRGB", then pages and zip when set.
fn describe(s: &ExportSettings) -> String {
    let file = match s.format {
        FileKind::Jpeg { quality } => format!("JPEG {quality}"),
        FileKind::Tiff { bits, compression } => {
            let packed = match compression {
                TiffCompression::None => "",
                TiffCompression::Lzw => " LZW",
                TiffCompression::Deflate => " Deflate",
            };
            format!("TIFF {bits}-bit{packed}")
        }
        FileKind::Png { bits } => format!("PNG {bits}-bit"),
        FileKind::Pdf { quality } => format!("PDF/X-4, pages JPEG {quality}"),
    };
    let profile = match &s.profile {
        ProfileChoice::Srgb => "sRGB".to_owned(),
        ProfileChoice::AdobeRgb => "Adobe RGB".to_owned(),
        ProfileChoice::DisplayP3 => "Display P3".to_owned(),
        ProfileChoice::Icc { path } => {
            let name = std::path::Path::new(path)
                .file_name()
                .map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
            format!("lab profile {name}")
        }
    };
    let mut out = format!("{} dpi, {file}, {profile}", s.dpi);
    if s.split == Split::Pages {
        out.push_str(", pages");
    }
    if s.zip {
        out.push_str(", zip");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_read_short() {
        let mut s = ExportSettings {
            format: FileKind::Jpeg { quality: 95 },
            profile: ProfileChoice::Srgb,
            intent: Default::default(),
            dpi: 300,
            split: Split::Spreads,
            naming: "{album}-{spread:02}".into(),
            zip: false,
            spreads: Vec::new(),
            cover: true,
        };
        assert_eq!(describe(&s), "300 dpi, JPEG 95, sRGB");
        s.format = FileKind::Tiff {
            bits: 16,
            compression: TiffCompression::Lzw,
        };
        s.profile = ProfileChoice::Icc {
            path: "C:/Labs/Lab Matte.icc".into(),
        };
        s.split = Split::Pages;
        s.zip = true;
        assert_eq!(
            describe(&s),
            "300 dpi, TIFF 16-bit LZW, lab profile Lab Matte.icc, pages, zip"
        );
        s.format = FileKind::Pdf { quality: 98 };
        s.zip = false;
        assert_eq!(
            describe(&s),
            "300 dpi, PDF/X-4, pages JPEG 98, lab profile Lab Matte.icc, pages"
        );
    }
}
