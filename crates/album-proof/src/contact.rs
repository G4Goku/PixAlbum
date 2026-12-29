//! Contact-sheet PDFs: an album's spreads (its cover first), or photos under their file names,
//! in a grid on A4 or A3 (`album-render`'s `print_sheet`), as `<title> contact sheet.pdf`.
//! Drawn a page at a time from the images the caller gives (the preview cache), into a hidden
//! part file first, so a stopped or failed sheet leaves nothing.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use album_doc::Album;
use album_export::naming::safe;
use album_render::{
    Cell, Fonts, Image, Images, PageLayout, PageText, Paper, draw_page, page_layout, picture,
    picture_width, render_proof_page, render_trimmed, write_pdf,
};

use crate::ProofError;
use crate::package::{ProofProgress, free_name};

/// How many pictures a page holds, at the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Large,
    Medium,
    Small,
}

pub enum Contents<'a> {
    Spreads {
        album: &'a Album,
        /// Spread indices, in album order.
        spreads: &'a [usize],
        /// Start with the whole cover, when the album has one.
        cover: bool,
        /// Mark every picture as a client proof is.
        proof: bool,
    },
    /// Photos by catalog id, each with its file name, in the order to show them.
    Photos(&'a [(u32, String)]),
}

pub struct ContactJob<'a> {
    pub of: Contents<'a>,
    /// The page title, and the file's name before "contact sheet".
    pub title: &'a str,
    /// The photos (with the project's looks). One without an image leaves its box empty.
    pub images: &'a dyn Images,
    pub fonts: &'a Fonts,
    /// The folder the file goes in.
    pub base: &'a Path,
    pub paper: Paper,
    pub density: Density,
    pub studio: Option<&'a str>,
}

#[derive(Debug)]
pub struct ContactMade {
    pub file: PathBuf,
    pub pages: usize,
    /// Photos of a photo sheet that had no image to show.
    pub without_preview: Vec<u32>,
}

#[derive(Clone, Copy)]
enum Item<'a> {
    Cover(&'a Album),
    Spread(&'a Album, usize),
    Photo(u32, &'a str),
}

impl Contents<'_> {
    fn items(&self) -> Vec<Item<'_>> {
        match self {
            Contents::Spreads {
                album,
                spreads,
                cover,
                ..
            } => (*cover && album.cover.is_some())
                .then_some(Item::Cover(album))
                .into_iter()
                .chain(spreads.iter().map(|&i| Item::Spread(album, i)))
                .collect(),
            Contents::Photos(photos) => photos
                .iter()
                .map(|(id, name)| Item::Photo(*id, name))
                .collect(),
        }
    }

    /// How many pictures there are: a job's steps.
    pub fn count(&self) -> usize {
        self.items().len()
    }

    fn layout(&self, paper: Paper, density: Density) -> PageLayout {
        match self {
            Contents::Spreads { album, .. } => {
                let trim = album.preset.spread();
                let at_least = match density {
                    Density::Large => 2,
                    Density::Medium => 8,
                    Density::Small => 18,
                };
                page_layout(paper, (trim.w / trim.h) as f32, at_least)
            }
            // Square boxes: upright and wide photos come out the same size.
            Contents::Photos(_) => {
                let at_least = match density {
                    Density::Large => 12,
                    Density::Medium => 20,
                    Density::Small => 35,
                };
                page_layout(paper, 1.0, at_least)
            }
        }
    }
}

/// Writes the contact sheet; returns where it went and how many pages it has.
pub fn make(job: &ContactJob, progress: &dyn ProofProgress) -> Result<ContactMade, ProofError> {
    let items = job.of.items();
    if items.is_empty() {
        return Err(ProofError::Write("there is nothing to show".into()));
    }
    fs::create_dir_all(job.base)?;
    let name = free_name(
        job.base,
        &format!("{} contact sheet", safe(job.title)),
        "pdf",
    );
    let part = job.base.join(format!(".{name}.part"));
    let written = write(job, &items, &part, progress);
    let file = job.base.join(format!("{name}.pdf"));
    match written.and_then(|made| Ok(fs::rename(&part, &file).map(|()| made)?)) {
        Ok((pages, without_preview)) => Ok(ContactMade {
            file,
            pages,
            without_preview,
        }),
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

fn write(
    job: &ContactJob,
    items: &[Item],
    part: &Path,
    progress: &dyn ProofProgress,
) -> Result<(usize, Vec<u32>), ProofError> {
    let layout = job.of.layout(job.paper, job.density);
    let pages: Vec<&[Item]> = items.chunks(layout.cells.len().max(1)).collect();
    let mut without = Vec::new();
    let mut out = Watched {
        to: BufWriter::new(File::create(part)?),
        failed: None,
    };
    write_pdf(&mut out, job.title, &layout, pages.len(), |p, canvas| {
        let mut cells = Vec::with_capacity(pages[p].len());
        for (&item, &at) in pages[p].iter().zip(&layout.cells) {
            if progress.cancelled() {
                return Err(ProofError::Cancelled);
            }
            let label = label(item);
            let picture =
                draw(job, item, at).map_err(|why| ProofError::Render(label.clone(), why))?;
            if let (None, Item::Photo(id, _)) = (&picture, item) {
                without.push(id);
            }
            cells.push(Cell { label, picture });
            progress.page_done();
        }
        let text = PageText {
            title: job.title,
            studio: job.studio,
            page: p + 1,
            pages: pages.len(),
        };
        draw_page(canvas, &layout, &text, &cells, job.fonts);
        Ok(())
    })?;
    out.finish()?;
    Ok((pages.len(), without))
}

fn label(item: Item) -> String {
    match item {
        Item::Cover(_) => "Cover".into(),
        Item::Spread(_, i) => format!("Spread {}", i + 1),
        Item::Photo(_, name) => name.to_owned(),
    }
}

/// The item's picture for the box `at`; `None` for a photo without an image.
fn draw(job: &ContactJob, item: Item, at: album_render::Rect) -> Result<Option<Image>, String> {
    let (view, index) = match item {
        Item::Photo(id, _) => {
            return job
                .images
                .image(id)
                .map(|image| picture(&image, at).map_err(|e| e.to_string()))
                .transpose();
        }
        Item::Cover(album) => (album.cover_view().ok_or("it has no cover")?, 0),
        Item::Spread(album, i) => (album.clone(), i),
    };
    let trim = view.preset.spread();
    let width = picture_width(at, (trim.w / trim.h) as f32);
    let marked = matches!(job.of, Contents::Spreads { proof: true, .. });
    let drawn = if marked {
        render_proof_page(&view, index, width, job.images, job.fonts, None)
    } else {
        render_trimmed(&view, index, width, job.images, job.fonts)
    };
    drawn
        .and_then(|image| picture(&image, at))
        .map(Some)
        .map_err(|e| e.to_string())
}

/// Skia's PDF writer goes on when a write fails (a full disk); this remembers that one did.
struct Watched<W> {
    to: W,
    failed: Option<io::Error>,
}

impl<W: Write> Watched<W> {
    fn finish(mut self) -> io::Result<()> {
        match self.failed.take() {
            Some(e) => Err(e),
            None => self.to.flush(),
        }
    }

    fn note<T>(&mut self, result: io::Result<T>) -> io::Result<T> {
        result.map_err(|e| {
            let kind = e.kind();
            self.failed.get_or_insert(e);
            kind.into()
        })
    }
}

impl<W: Write> Write for Watched<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let result = self.to.write_all(bytes).map(|()| bytes.len());
        self.note(result)
    }

    fn flush(&mut self) -> io::Result<()> {
        let result = self.to.flush();
        self.note(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Full;

    impl Write for Full {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::StorageFull.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_full_disk_is_not_a_finished_sheet() {
        let mut out = Watched {
            to: Full,
            failed: None,
        };
        let layout = page_layout(Paper::A4, 1.0, 12);
        let drawn: Result<(), ()> = write_pdf(&mut out, "Full", &layout, 1, |_, _| Ok(()));
        assert!(drawn.is_ok(), "Skia does not say");
        assert_eq!(out.finish().unwrap_err().kind(), io::ErrorKind::StorageFull);
    }
}
