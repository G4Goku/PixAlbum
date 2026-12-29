//! Social carousels: the album's spreads (and its front cover, first) as 4:5 slides, numbered in
//! the order they are posted, in `<album> carousel/`. A spread is two slides that swipe as one
//! picture (`album-render`'s `spread_slides`). Instagram takes 20 slides a post, so a longer
//! carousel is cut into `post 1/`, `post 2/`… without splitting a spread; the studio's name goes
//! on the last slide of each post. Drawn from the images the caller gives (the preview cache),
//! written in a hidden part folder first, so a stopped or failed carousel leaves nothing.

use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use album_doc::Album;
use album_export::encode::{Format, Picture, encode};
use album_export::naming::safe;
use album_export::profiles::RgbSpace;
use album_export::source::Buffer;
use album_render::{Fonts, Image, Images, cover_slide, rgba_pixels, spread_slides};

use crate::ProofError;
use crate::package::{ProofProgress, free_name};

/// The most slides Instagram takes in one post.
pub const PER_POST: usize = 20;
const QUALITY: u8 = 92;
/// Screen pictures: the number only labels the file.
const DPI: u32 = 72;

pub struct CarouselJob<'a> {
    pub album: &'a Album,
    /// The photos (with the project's looks).
    pub images: &'a dyn Images,
    pub fonts: &'a Fonts,
    /// The folder the carousel's folder goes in.
    pub base: &'a Path,
    /// Spread indices, in album order.
    pub spreads: &'a [usize],
    /// Start with the front cover, when the album has one.
    pub cover: bool,
    pub band: [u8; 3],
    pub studio: Option<&'a str>,
}

#[derive(Debug)]
pub struct CarouselMade {
    pub folder: PathBuf,
    pub slides: usize,
    pub posts: usize,
}

/// What a carousel shows, in order: one slide for the cover, two for each spread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Cover,
    Spread(usize),
}

impl Item {
    pub fn slides(self) -> usize {
        match self {
            Item::Cover => 1,
            Item::Spread(_) => 2,
        }
    }
}

/// The carousel's items: the cover when asked for and there is one, then the spreads.
pub fn items(album: &Album, cover: bool, spreads: &[usize]) -> Vec<Item> {
    let cover = (cover && album.cover.is_some()).then_some(Item::Cover);
    cover
        .into_iter()
        .chain(spreads.iter().map(|&i| Item::Spread(i)))
        .collect()
}

/// The items cut into posts of at most [`PER_POST`] slides, a spread's two never apart.
pub fn posts(items: &[Item]) -> Vec<Vec<Item>> {
    let mut out: Vec<Vec<Item>> = Vec::new();
    let mut room = 0;
    for &item in items {
        if item.slides() > room || out.is_empty() {
            out.push(Vec::new());
            room = PER_POST;
        }
        room -= item.slides();
        if let Some(post) = out.last_mut() {
            post.push(item);
        }
    }
    out
}

/// Writes the carousel; returns where it went and how many slides and posts it has.
pub fn make(job: &CarouselJob, progress: &dyn ProofProgress) -> Result<CarouselMade, ProofError> {
    let items = items(job.album, job.cover, job.spreads);
    if items.is_empty() {
        return Err(ProofError::Write("there are no spreads to show".into()));
    }
    fs::create_dir_all(job.base)?;
    let name = free_name(
        job.base,
        &format!("{} carousel", safe(&job.album.name)),
        "zip",
    );
    let part = job.base.join(format!(".{name}.part"));
    if part.exists() {
        fs::remove_dir_all(&part)?;
    }
    fs::create_dir_all(&part)?;
    let posts = posts(&items);
    let slides = match write(job, &posts, &part, progress) {
        Ok(slides) => slides,
        Err(e) => {
            let _ = fs::remove_dir_all(&part);
            return Err(e);
        }
    };
    let folder = job.base.join(&name);
    fs::rename(&part, &folder)?;
    Ok(CarouselMade {
        folder,
        slides,
        posts: posts.len(),
    })
}

fn write(
    job: &CarouselJob,
    posts: &[Vec<Item>],
    part: &Path,
    progress: &dyn ProofProgress,
) -> Result<usize, ProofError> {
    let mut total = 0;
    for (p, post) in posts.iter().enumerate() {
        let dir = if posts.len() > 1 {
            part.join(format!("post {}", p + 1))
        } else {
            part.to_path_buf()
        };
        fs::create_dir_all(&dir)?;
        let mut n = 0;
        for (i, &item) in post.iter().enumerate() {
            if progress.cancelled() {
                return Err(ProofError::Cancelled);
            }
            let studio = if i + 1 == post.len() {
                job.studio
            } else {
                None
            };
            let (label, slides) = draw(job, item, studio)?;
            for slide in slides {
                n += 1;
                save(&slide, &dir.join(format!("{n:02}.jpg")))
                    .map_err(|why| ProofError::Render(label.clone(), why))?;
            }
            progress.page_done();
        }
        total += n;
    }
    Ok(total)
}

fn draw(
    job: &CarouselJob,
    item: Item,
    studio: Option<&str>,
) -> Result<(String, Vec<Image>), ProofError> {
    let (label, drawn) = match item {
        Item::Cover => (
            "the cover".to_owned(),
            cover_slide(job.album, job.images, job.fonts, job.band, studio)
                .map(|s| s.into_iter().collect()),
        ),
        Item::Spread(index) => (
            format!("spread {}", index + 1),
            spread_slides(job.album, index, job.images, job.fonts, job.band, studio)
                .map(|s| s.to_vec()),
        ),
    };
    drawn
        .map(|slides| (label.clone(), slides))
        .map_err(|e| ProofError::Render(label, e.to_string()))
}

/// A slide as an sRGB JPEG with its profile, as phones and Instagram expect.
fn save(slide: &Image, path: &Path) -> Result<(), String> {
    let rgba = rgba_pixels(slide).ok_or("its pixels could not be read")?;
    let rgb: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    let picture = Picture {
        width: slide.width() as u32,
        height: slide.height() as u32,
        pixels: Buffer::U8(rgb),
    };
    let file = File::create(path).map_err(|e| e.to_string())?;
    encode(
        &picture,
        Format::Jpeg { quality: QUALITY },
        RgbSpace::Srgb.icc(),
        DPI,
        BufWriter::new(file),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slides(post: &[Item]) -> usize {
        post.iter().map(|i| i.slides()).sum()
    }

    #[test]
    fn posts_hold_twenty_slides_and_keep_spreads_whole() {
        let ten: Vec<Item> = (0..10).map(Item::Spread).collect();
        assert_eq!(posts(&ten).len(), 1, "ten spreads are twenty slides");

        let mut with_cover = vec![Item::Cover];
        with_cover.extend((0..12).map(Item::Spread));
        let cut = posts(&with_cover);
        assert_eq!(cut.len(), 2);
        assert_eq!(
            slides(&cut[0]),
            19,
            "the cover and nine spreads; a tenth would split"
        );
        assert_eq!(cut[1], (9..12).map(Item::Spread).collect::<Vec<_>>());
        assert!(cut.iter().all(|p| slides(p) <= PER_POST));
        assert!(posts(&[]).is_empty());
    }
}
