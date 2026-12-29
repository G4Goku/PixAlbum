//! The export run: every selected spread rendered, converted, split and written, several at a
//! time within a memory budget, cancellable, and resumable through the folder's manifest.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use album_doc::{Album, CustomFonts, Looks};
use album_render::{Fonts, WithLooks};

use crate::Error;
use crate::budget::{Budget, estimate, lock};
use crate::compose::device;
use crate::cover::COVER;
use crate::encode::Format;
use crate::folder::{make_zip, remove_files, write_picture};
use crate::manifest::{FileEntry, Manifest, PrintedPhoto, SpreadDone, spread_key};
use crate::naming::file_names;
use crate::output::{Target, pages, render_picture};
use crate::run_pdf::{PARTS, PdfRun, drop_pdfs, make_pdfs, part_name};
use crate::settings::{ExportSettings, Split};
use crate::source::{Depth, Sources};
use crate::spread::{Conversions, spread_layers};

/// How hard an export may work the machine.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Spreads rendered at once, at most.
    pub threads: usize,
    /// Memory the spreads in flight may hold together (estimated), in bytes.
    pub memory: usize,
    /// The compositing surface's size, in bytes.
    pub band_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            threads: std::thread::available_parallelism().map_or(2, |n| n.get()),
            memory: 1 << 30,
            band_bytes: 64 << 20,
        }
    }
}

/// One export: the album, how, and where.
pub struct Export<'a> {
    pub album: &'a Album,
    pub settings: &'a ExportSettings,
    pub folder: &'a Path,
    pub sources: &'a dyn Sources,
    /// The bundled fonts (`assets/fonts`); None leaves text out.
    pub fonts_dir: Option<&'a Path>,
    /// The looks frames can name: the built-ins and the project's own.
    pub looks: &'a Looks,
    /// The fonts text can name: the bundled ones and the user's own.
    pub fonts: &'a CustomFonts,
    pub limits: Limits,
}

/// Progress and cancelling, from the job that runs the export.
pub trait Progress: Sync {
    fn is_cancelled(&self) -> bool {
        false
    }
    /// One more spread is in the folder (written or reused).
    fn spread_done(&self) {}
}

impl Progress for () {}

/// What an export did.
#[derive(Debug, Clone)]
pub struct Outcome {
    /// The export's files in album order: (spread index, file). A PDF export lists its PDFs:
    /// the album's at `WHOLE`, the cover's at `COVER`.
    pub files: Vec<(usize, FileEntry)>,
    /// Every photo as printed: (spread index, photo).
    pub photos: Vec<(usize, PrintedPhoto)>,
    pub zip: Option<FileEntry>,
    pub written: u32,
    pub reused: u32,
    /// Files of earlier exports this one replaced or no longer has.
    pub removed: Vec<String>,
    /// The output profile's description.
    pub profile: String,
    pub seconds: f64,
}

/// Runs the export. Finished spreads stay in the folder's manifest even when a later one fails
/// or the export is cancelled, so the next run reuses them.
pub fn run(export: &Export, progress: &dyn Progress) -> Result<Outcome, Error> {
    let started = Instant::now();
    let (album, settings, folder) = (export.album, export.settings, export.folder);
    settings.check()?;
    let output = settings.output_profile()?;
    let (format, depth) = settings.file();
    let target = Target::new(&output, depth, settings.intent)?;
    let selected: Vec<usize> = (0..album.spreads.len())
        .filter(|&i| settings.spreads.is_empty() || settings.spreads.contains(&album.spreads[i].id))
        .collect();
    let cover_view = settings.cover.then(|| album.cover_view()).flatten();
    if selected.is_empty() && cover_view.is_none() {
        return Err(Error::Settings("there are no spreads to export".into()));
    }
    std::fs::create_dir_all(folder)
        .map_err(|e| Error::Write(format!("{}: {e}", folder.display())))?;
    let (mut names, mut cover_name) = file_names(album, settings, format);
    let pdf = settings.is_pdf();
    if pdf {
        std::fs::create_dir_all(folder.join(PARTS))
            .map_err(|e| Error::Write(format!("{PARTS}: {e}")))?;
        for n in names.iter_mut().flatten() {
            *n = part_name(n);
        }
        cover_name = part_name(&cover_name);
    }
    let split = settings.split == Split::Pages;
    let mut items: Vec<Item> = selected
        .iter()
        .map(|&i| Item {
            album,
            index: i,
            id: album.spreads[i].id,
            at: i,
            names: names[i].clone(),
            split,
        })
        .collect();
    if let Some(view) = &cover_view {
        items.push(Item {
            album: view,
            index: 0,
            id: view.spreads[0].id,
            at: COVER,
            names: vec![cover_name],
            split: false,
        });
    }
    let mut manifest = Manifest::load(folder)
        .filter(|m| m.album == album.id)
        .unwrap_or_else(|| Manifest {
            album: album.id.clone(),
            ..Manifest::default()
        });
    let mut removed = Vec::new();
    if settings.spreads.is_empty() {
        // Spreads deleted from the album since the last export.
        let gone: Vec<u32> = manifest
            .spreads
            .keys()
            .copied()
            .filter(|id| !album.spreads.iter().any(|s| s.id == *id) && !album.is_cover(*id))
            .collect();
        for id in gone {
            let done = manifest.spreads.remove(&id).expect("listed");
            removed.extend(remove_files(folder, &done.files, &[]));
        }
    }

    let mut todo = Vec::new();
    let mut reused = 0;
    for (n, item) in items.iter().enumerate() {
        let key = spread_key(item.album, item.index, settings, export.looks, export.fonts);
        if manifest.reusable(folder, item.id, &key).is_some() {
            reused += 1;
            progress.spread_done();
        } else {
            todo.push((n, key));
        }
    }

    let shared = Shared {
        manifest: Mutex::new(manifest),
        removed: Mutex::new(removed),
        budget: Budget::new(export.limits.memory),
        failed: Mutex::new(None),
        next: AtomicUsize::new(0),
    };
    let conversions = Conversions::default();
    let job = Job {
        export,
        target: &target,
        format,
        depth,
        items: &items,
        conversions: &conversions,
    };
    let workers = export.limits.threads.clamp(1, todo.len().max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| job.work(&todo, &shared, progress));
        }
    });
    let Shared {
        manifest,
        removed,
        failed,
        ..
    } = shared;
    let mut manifest = manifest
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    let mut removed = removed.into_inner().unwrap_or_else(PoisonError::into_inner);
    if let Some(e) = failed.into_inner().unwrap_or_else(PoisonError::into_inner) {
        return Err(e);
    }
    if progress.is_cancelled() {
        return Err(Error::Cancelled);
    }

    let mut files = Vec::new();
    let mut photos = Vec::new();
    for item in &items {
        let done = &manifest.spreads[&item.id];
        files.extend(done.files.iter().map(|f| (item.at, f.clone())));
        photos.extend(done.photos.iter().map(|p| (item.at, p.clone())));
    }
    let cancelled = || progress.is_cancelled();
    if pdf {
        let run = PdfRun {
            album,
            settings,
            folder,
            output: &output,
        };
        let made = make_pdfs(&run, &files, &mut manifest, &mut removed, &cancelled);
        // The parts stay in the manifest either way, so a failed or stopped PDF resumes.
        manifest.save(folder)?;
        files = made?;
    } else {
        drop_pdfs(folder, &mut manifest, &mut removed);
    }
    let old_zip = manifest.zip.take();
    if let Some(z) = &old_zip {
        removed.extend(remove_files(folder, std::slice::from_ref(z), &[]));
    }
    let zip = if settings.zip {
        Some(make_zip(folder, album, &files)?)
    } else {
        None
    };
    manifest.zip = zip.clone();
    manifest.save(folder)?;
    Ok(Outcome {
        files,
        photos,
        zip,
        written: todo.len() as u32,
        reused,
        removed,
        profile: output.description().to_owned(),
        seconds: started.elapsed().as_secs_f64(),
    })
}

/// One file set to make: a spread, or the cover drawn from the cover view.
struct Item<'a> {
    album: &'a Album,
    index: usize,
    /// The spread's id, its key in the manifest.
    id: u32,
    /// Its place in the outcome: the spread's index, or `COVER`.
    at: usize,
    names: Vec<String>,
    split: bool,
}

struct Shared {
    manifest: Mutex<Manifest>,
    removed: Mutex<Vec<String>>,
    budget: Budget,
    failed: Mutex<Option<Error>>,
    next: AtomicUsize,
}

struct Job<'a> {
    export: &'a Export<'a>,
    target: &'a Target,
    format: Format,
    depth: Depth,
    items: &'a [Item<'a>],
    conversions: &'a Conversions,
}

impl Job<'_> {
    /// One worker: takes spreads until none are left, one fails or the export is cancelled.
    /// `todo` holds (item, key) pairs.
    fn work(&self, todo: &[(usize, String)], shared: &Shared, progress: &dyn Progress) {
        let mut fonts = None;
        let own = self.export.fonts.clone().for_album(self.export.album);
        loop {
            let stop = || progress.is_cancelled() || lock(&shared.failed).is_some();
            if stop() {
                return;
            }
            let Some((n, key)) = todo.get(shared.next.fetch_add(1, Ordering::Relaxed)) else {
                return;
            };
            let item = &self.items[*n];
            let fonts = fonts.get_or_insert_with(|| {
                self.export
                    .fonts_dir
                    .and_then(|d| Fonts::load_with(d, &own).ok())
                    .unwrap_or_else(Fonts::none)
            });
            let bytes = estimate(
                item.album,
                item.index,
                self.export.settings,
                self.depth,
                self.export.limits.band_bytes,
            );
            shared.budget.reserve(bytes);
            let result = if stop() {
                Ok(None)
            } else {
                self.spread(item, key, fonts).map(Some)
            };
            shared.budget.release(bytes);
            match result {
                Ok(Some(done)) => {
                    let id = item.id;
                    let mut manifest = lock(&shared.manifest);
                    if let Some(old) = manifest.spreads.insert(id, done) {
                        let keep: Vec<&str> = manifest.spreads[&id]
                            .files
                            .iter()
                            .map(|f| f.name.as_str())
                            .collect();
                        lock(&shared.removed).extend(remove_files(
                            self.export.folder,
                            &old.files,
                            &keep,
                        ));
                    }
                    if let Err(e) = manifest.save(self.export.folder) {
                        lock(&shared.failed).get_or_insert(e);
                        return;
                    }
                    drop(manifest);
                    progress.spread_done();
                }
                Ok(None) => return,
                Err(e) => {
                    lock(&shared.failed).get_or_insert(e);
                    return;
                }
            }
        }
    }

    /// Renders the item's spread and writes its files.
    fn spread(&self, item: &Item, key: &str, fonts: &Fonts) -> Result<SpreadDone, Error> {
        let (album, index, settings) = (item.album, item.index, self.export.settings);
        let px_per_mm = settings.px_per_mm();
        let d = device(album, px_per_mm);
        let layers = spread_layers(
            album,
            index,
            &d,
            self.export.sources,
            &self.target.working,
            self.depth,
            self.conversions,
        )?;
        let images = WithLooks {
            images: &layers,
            looks: self.export.looks,
        };
        let picture = render_picture(
            album,
            index,
            px_per_mm,
            &images,
            fonts,
            self.target,
            self.export.limits.band_bytes,
        )?;
        let photos = layers
            .uses
            .iter()
            .map(|u| PrintedPhoto {
                frame: u.frame,
                photo: u.photo,
                ppi: u.ppi,
            })
            .collect();
        drop(layers);
        let pictures = if item.split {
            pages(picture, album, px_per_mm)
        } else {
            vec![picture]
        };
        // A PDF's parts carry no profile: the PDF names their colours.
        let icc = if settings.is_pdf() {
            &[][..]
        } else {
            self.target.output.icc()
        };
        let files = pictures
            .iter()
            .zip(&item.names)
            .map(|(picture, name)| {
                write_picture(
                    self.export.folder,
                    name,
                    picture,
                    self.format,
                    icc,
                    settings.dpi,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SpreadDone {
            key: key.to_owned(),
            files,
            photos,
        })
    }
}
