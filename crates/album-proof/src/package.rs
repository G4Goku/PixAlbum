//! A proof package: the cover and every spread as low-resolution, watermarked JPEGs with the
//! flipbook page, in `<album> proof N/` and `<album> proof N.zip`. Drawn from whatever images
//! the caller gives (the app's preview cache), never from the originals. It is written in a
//! hidden part folder first, so a stopped or failed proof leaves nothing behind.

use std::fs;
use std::path::{Path, PathBuf};

use album_doc::Album;
use album_export::naming::safe;
use album_export::zip::zip_files;
use album_render::{Fonts, Images, encode_jpeg, render_proof_page};

use crate::ProofError;
use crate::flipbook::{COMMENTS_VERSION, FlipbookData, FlipbookPage, Since, page};
use crate::round::{ProofPage, ProofRound, spread_hash};

/// Proof pages are this many pixels across: enough to judge a layout, too few to print.
pub const WIDTH: u32 = 1600;
const QUALITY: u32 = 82;
const IMAGES: &str = "spreads";

pub struct ProofJob<'a> {
    pub album: &'a Album,
    /// The photos (with the project's looks).
    pub images: &'a dyn Images,
    pub fonts: &'a Fonts,
    /// The folder the proof's folder and zip go in.
    pub base: &'a Path,
    pub round: u32,
    pub id: &'a str,
    pub studio: Option<&'a str>,
    pub at_ms: f64,
    /// The album's proof before this one: the client is told which pages changed since.
    pub previous: Option<&'a ProofRound>,
}

pub trait ProofProgress {
    fn cancelled(&self) -> bool;
    fn page_done(&self);
}

#[derive(Debug)]
pub struct Made {
    pub folder: PathBuf,
    pub zip: PathBuf,
    pub pages: Vec<ProofPage>,
}

/// How many pages a proof of the album has: its cover, then its spreads.
pub fn page_count(album: &Album) -> usize {
    usize::from(album.cover.is_some()) + album.spreads.len()
}

/// Writes the proof; returns where it went and what each page showed.
pub fn make(job: &ProofJob, progress: &dyn ProofProgress) -> Result<Made, ProofError> {
    fs::create_dir_all(job.base)?;
    let name = free_name(
        job.base,
        &format!("{} proof {}", safe(&job.album.name), job.round),
        "zip",
    );
    let part = job.base.join(format!(".{name}.part"));
    if part.exists() {
        fs::remove_dir_all(&part)?;
    }
    fs::create_dir_all(part.join(IMAGES))?;
    let pages = match write_pages(job, &part, progress) {
        Ok(pages) => pages,
        Err(e) => {
            let _ = fs::remove_dir_all(&part);
            return Err(e);
        }
    };
    let folder = job.base.join(&name);
    fs::rename(&part, &folder)?;

    let zip = job.base.join(format!("{name}.zip"));
    let zip_part = job.base.join(format!(".{name}.zip.part"));
    let mut files = vec![(format!("{name}/index.html"), folder.join("index.html"))];
    for entry in fs::read_dir(folder.join(IMAGES))? {
        let file = entry?.file_name().to_string_lossy().into_owned();
        files.push((
            format!("{name}/{IMAGES}/{file}"),
            folder.join(IMAGES).join(&file),
        ));
    }
    files[1..].sort();
    zip_files(&zip_part, &files).map_err(|e| ProofError::Write(e.to_string()))?;
    fs::rename(&zip_part, &zip)?;
    Ok(Made { folder, zip, pages })
}

/// Draws and writes each page and the flipbook into `dir`.
fn write_pages(
    job: &ProofJob,
    dir: &Path,
    progress: &dyn ProofProgress,
) -> Result<Vec<ProofPage>, ProofError> {
    let album = job.album;
    let digits = album.spreads.len().to_string().len().max(2);
    let cover = album.cover.as_ref().and_then(|_| album.cover_view());
    let mut shown: Vec<(&Album, usize, Option<u32>, String, String)> = Vec::new();
    if let Some(view) = &cover {
        shown.push((view, 0, None, "Cover".into(), "cover.jpg".into()));
    }
    for (i, spread) in album.spreads.iter().enumerate() {
        let n = i + 1;
        shown.push((
            album,
            i,
            Some(spread.id),
            format!("Spread {n}"),
            format!("{n:0digits$}.jpg"),
        ));
    }

    let mut records = Vec::new();
    let mut pages = Vec::new();
    for (drawn, index, spread, label, file) in shown {
        if progress.cancelled() {
            return Err(ProofError::Cancelled);
        }
        let image = render_proof_page(drawn, index, WIDTH, job.images, job.fonts, job.studio)
            .map_err(|e| ProofError::Render(label.clone(), e.to_string()))?;
        let jpeg = encode_jpeg(&image, QUALITY)
            .ok_or_else(|| ProofError::Render(label.clone(), "JPEG".into()))?;
        fs::write(dir.join(IMAGES).join(&file), jpeg)?;
        let hash = spread_hash(&drawn.spreads[index]);
        let since =
            job.previous.map(
                |before| match before.pages.iter().find(|p| p.spread == spread) {
                    Some(p) if p.hash == hash => None,
                    Some(_) => Some(Since::Changed),
                    None => Some(Since::New),
                },
            );
        records.push(ProofPage { spread, hash });
        pages.push(FlipbookPage {
            spread,
            label,
            file: format!("{IMAGES}/{file}"),
            width: image.width() as u32,
            height: image.height() as u32,
            since: since.flatten(),
        });
        progress.page_done();
    }

    let data = FlipbookData {
        share: false,
        proof: job.id.to_owned(),
        album: album.id.clone(),
        album_name: album.name.clone(),
        studio: job
            .studio
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        round: job.round,
        at_ms: job.at_ms,
        comments_version: COMMENTS_VERSION,
        previous: job.previous.map(|r| r.n),
        pages,
    };
    fs::write(dir.join("index.html"), page(&data))?;
    Ok(records)
}

/// `name`, or `name (2)`, `name (3)`… when a folder of that name, or a file of it with
/// the extension `ext`, is there already.
pub(crate) fn free_name(base: &Path, name: &str, ext: &str) -> String {
    let taken = |n: &str| base.join(n).exists() || base.join(format!("{n}.{ext}")).exists();
    if !taken(name) {
        return name.to_owned();
    }
    (2..)
        .map(|i| format!("{name} ({i})"))
        .find(|n| !taken(n))
        .expect("a free name")
}
