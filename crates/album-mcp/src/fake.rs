//! Tests only: a project on disk with five photos, and a stand-in for the app.

use std::sync::{Arc, Mutex};

use album_catalog::{
    Camera, Catalog, MarkSet, NewPhoto, PhotoWriter, Project, read_marks, write_marks,
};
use album_doc::{Album, AlbumSession, History, NewAlbum, Preset, builtin_presets};
use album_jobs::JobProgress;
use album_library::{LayoutSpec, SpreadColors};
use tempfile::TempDir;

use crate::host::{
    AlbumBrief, Changed, Checked, ClientNotes, Finding, Host, Marked, OpenProject, ProofStarted,
    Sheet, SheetOf, Started, Work,
};

/// 2026-12-20 00:00 as local wall-clock ms.
const DAY: i64 = 1_797_724_800_000;

fn at(hour: i64, minute: i64, second: i64) -> Option<i64> {
    Some(DAY + ((hour * 60 + minute) * 60 + second) * 1000)
}

fn camera(make: &str, model: &str) -> Option<Camera> {
    Some(Camera {
        make: Some(make.into()),
        model: Some(model.into()),
        serial: None,
    })
}

/// A preflight or export call: album, spreads and, for an export, the folder.
pub(crate) type Delivered = (String, Vec<u32>, Option<String>);

pub(crate) struct FakeHost {
    pub project: Option<OpenProject>,
    pub jobs: Mutex<Vec<JobProgress>>,
    /// The ids of each mark call.
    pub marked: Mutex<Vec<Vec<i64>>>,
    pub albums: Vec<AlbumBrief>,
    /// What preflight finds, whatever the spreads.
    pub findings: Mutex<Vec<Finding>>,
    /// Each preflight and export call: album, spreads, folder.
    pub delivered: Mutex<Vec<Delivered>>,
    /// Albums made with `create`, with their undo history; when there are any, `albums` lists
    /// them instead of the fixed ones.
    pub designs: Mutex<Vec<AlbumSession>>,
    /// The album open in the stand-in app.
    pub open: Mutex<Option<String>>,
    /// Each sheet asked for, with its width. A sheet holds 4 spreads or 6 photos.
    pub sheets: Mutex<Vec<(SheetOf, u32)>>,
    /// What the next sheets report as soft.
    pub soft: Mutex<usize>,
    /// The client's answers `view` lists.
    pub client: Mutex<ClientNotes>,
    _dir: Option<TempDir>,
}

impl FakeHost {
    /// No project open.
    pub fn empty() -> Arc<Self> {
        Arc::new(Self {
            project: None,
            jobs: Mutex::default(),
            marked: Mutex::default(),
            albums: Vec::new(),
            findings: Mutex::default(),
            delivered: Mutex::default(),
            designs: Mutex::default(),
            open: Mutex::default(),
            sheets: Mutex::default(),
            soft: Mutex::default(),
            client: Mutex::default(),
            _dir: None,
        })
    }

    /// "Wedding", with DSC_0001–0003 (Nikon Z 6), IMG_0001 (Canon EOS R6) and scan.jpg (no
    /// camera or time).
    pub fn wedding() -> Arc<Self> {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::create(dir.path(), "Wedding").unwrap();
        let base = NewPhoto {
            folder: "D:/Shoots/Wedding".into(),
            size: 1000,
            mtime_ms: 1,
            format: "jpeg".into(),
            width: 6000,
            height: 4000,
            orientation: 1,
            imported_ms: 2,
            ..NewPhoto::default()
        };
        let nikon = camera("NIKON CORPORATION", "NIKON Z 6");
        let photos = [
            NewPhoto {
                name: "DSC_0001.jpg".into(),
                fp: "f1".into(),
                camera: nikon.clone(),
                captured_ms: at(15, 0, 0),
                ..base.clone()
            },
            NewPhoto {
                name: "DSC_0002.jpg".into(),
                fp: "f2".into(),
                camera: nikon.clone(),
                captured_ms: at(15, 3, 0),
                rating: 3,
                flag: 1,
                keywords: vec!["Bride".into()],
                ..base.clone()
            },
            NewPhoto {
                name: "DSC_0003.jpg".into(),
                fp: "f3".into(),
                camera: nikon,
                captured_ms: at(15, 6, 0),
                orientation: 6,
                flag: -1,
                ..base.clone()
            },
            NewPhoto {
                name: "IMG_0001.jpg".into(),
                fp: "f4".into(),
                camera: camera("Canon", "Canon EOS R6"),
                captured_ms: at(15, 1, 30),
                label: Some("green".into()),
                rating: 5,
                ..base.clone()
            },
            NewPhoto {
                name: "scan.jpg".into(),
                fp: "f5".into(),
                width: 0,
                height: 0,
                ..base
            },
        ];
        let albums = vec![
            album("1a2b3c4d", "Wedding", 30),
            album("5e6f7a8b", "Reception", 12),
        ];
        Self::with_photos(dir, &mut project, &photos, albums)
    }

    /// A day-long wedding of `n` photos from two cameras, as a photographer delivers it from
    /// Lightroom: keywords family (every 4th), couple (every 3rd) and decor (every 10th), stars
    /// on a third, a few picks and rejects.
    pub fn shoot(n: usize) -> Arc<Self> {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project::create(dir.path(), "Wedding").unwrap();
        let cameras = [
            camera("NIKON CORPORATION", "NIKON Z 6"),
            camera("Canon", "Canon EOS R6"),
        ];
        let photos: Vec<NewPhoto> = (0..n)
            .map(|i| {
                let keywords = [(4, "family"), (3, "couple"), (10, "decor")]
                    .iter()
                    .filter(|(every, _)| i % every == 0)
                    .map(|(_, k)| (*k).to_owned())
                    .collect();
                // Four events, gaps of an hour between them, 40 s between photos.
                let at = DAY
                    + 9 * 3_600_000
                    + (i / (n / 4).max(1)) as i64 * 3_600_000
                    + i as i64 * 40_000;
                NewPhoto {
                    folder: "D:/Shoots/Wedding".into(),
                    name: format!("DSC_{:04}.jpg", i + 1),
                    fp: format!("f{}", i + 1),
                    size: 1000,
                    mtime_ms: 1,
                    format: "jpeg".into(),
                    width: 6000,
                    height: 4000,
                    orientation: if i % 9 == 0 { 6 } else { 1 },
                    imported_ms: 2,
                    camera: cameras[i % 2].clone(),
                    captured_ms: Some(at),
                    rating: if i % 3 == 0 { [3, 4, 5][i / 3 % 3] } else { 0 },
                    flag: match i % 25 {
                        0 => 1,
                        7 => -1,
                        _ => 0,
                    },
                    keywords,
                    ..NewPhoto::default()
                }
            })
            .collect();
        Self::with_photos(dir, &mut project, &photos, Vec::new())
    }

    fn with_photos(
        dir: TempDir,
        project: &mut Project,
        photos: &[NewPhoto],
        albums: Vec<AlbumBrief>,
    ) -> Arc<Self> {
        let catalog = project.catalog_mut();
        let tx = catalog.begin_write().unwrap();
        let mut writer = PhotoWriter::default();
        for photo in photos {
            writer.insert(&tx, photo).unwrap();
        }
        tx.commit().unwrap();
        Arc::new(Self {
            project: Some(OpenProject {
                name: project.name().into(),
                catalog: project.catalog_path(),
            }),
            jobs: Mutex::default(),
            marked: Mutex::default(),
            albums,
            findings: Mutex::default(),
            delivered: Mutex::default(),
            designs: Mutex::default(),
            open: Mutex::default(),
            sheets: Mutex::default(),
            soft: Mutex::default(),
            client: Mutex::default(),
            _dir: Some(dir),
        })
    }
}

fn album(id: &str, name: &str, spreads: u32) -> AlbumBrief {
    AlbumBrief {
        id: id.into(),
        name: name.into(),
        spreads,
        open: false,
    }
}

impl Host for FakeHost {
    fn project(&self) -> Option<OpenProject> {
        self.project.clone()
    }

    fn jobs(&self) -> Vec<JobProgress> {
        self.jobs.lock().unwrap().clone()
    }

    fn mark(&self, ids: &[i64], set: &MarkSet) -> Result<Marked, String> {
        self.marked.lock().unwrap().push(ids.to_vec());
        let project = self.project.as_ref().ok_or("no project")?;
        let mut catalog = Catalog::open(&project.catalog).map_err(|e| e.to_string())?;
        let current = read_marks(catalog.conn(), ids).map_err(|e| e.to_string())?;
        let changes: Vec<_> = current
            .iter()
            .filter_map(|(id, before)| {
                let after = set.apply(before);
                (after != *before).then_some((*id, after))
            })
            .collect();
        let tx = catalog.begin_write().map_err(|e| e.to_string())?;
        write_marks(&tx, changes.iter().map(|(id, m)| (*id, m))).map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(Marked {
            changed: changes.len() as u32,
            message: set.describe(current.len()),
        })
    }

    fn undo(&self) -> Result<Marked, String> {
        Ok(Marked {
            changed: 0,
            message: "Nothing to undo".into(),
        })
    }

    fn albums(&self) -> Result<Vec<AlbumBrief>, String> {
        self.project
            .as_ref()
            .ok_or("No project open: open one in PixAlbum first.")?;
        let designs = self.designs.lock().unwrap();
        if designs.is_empty() {
            return Ok(self.albums.clone());
        }
        let open = self.open.lock().unwrap().clone();
        Ok(designs
            .iter()
            .map(|s| AlbumBrief {
                id: s.album().id.clone(),
                name: s.album().name.clone(),
                spreads: s.album().spreads.len() as u32,
                open: open.as_deref() == Some(s.album().id.as_str()),
            })
            .collect())
    }

    fn album(&self, id: &str) -> Result<Album, String> {
        self.designs
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.album().id == id)
            .map(|s| s.album().clone())
            .ok_or_else(|| format!("Album {id} is not in this project."))
    }

    fn presets(&self) -> Vec<Preset> {
        builtin_presets().to_vec()
    }

    fn saved_layouts(&self) -> Vec<LayoutSpec> {
        Vec::new()
    }

    fn looks(&self) -> album_doc::Looks {
        match self.project.as_ref().and_then(|p| p.catalog.parent()) {
            Some(root) => album_library::project_looks(root),
            None => album_doc::Looks::builtin(),
        }
    }

    fn fonts(&self) -> album_doc::CustomFonts {
        let root = self.project.as_ref().and_then(|p| p.catalog.parent());
        album_doc::CustomFonts::load(root, std::path::Path::new("no-fonts"))
    }

    fn colors(&self) -> Arc<SpreadColors> {
        Arc::new(SpreadColors::new("no-previews".into()))
    }

    fn create(&self, spec: NewAlbum) -> Result<String, String> {
        let mut designs = self.designs.lock().unwrap();
        let id = format!("b{}", designs.len() + 1);
        let album = Album::new(id.clone(), spec, 0.0).map_err(|e| e.to_string())?;
        designs.push(AlbumSession::new(album, History::default()));
        *self.open.lock().unwrap() = Some(id.clone());
        Ok(id)
    }

    fn change(&self, id: &str, work: &mut Work<'_>) -> Result<Changed, String> {
        let project = self.project.as_ref().ok_or("no project")?;
        let catalog = Catalog::open(&project.catalog).map_err(|e| e.to_string())?;
        let mut designs = self.designs.lock().unwrap();
        let session = designs
            .iter_mut()
            .find(|s| s.album().id == id)
            .ok_or_else(|| format!("Album {id} is not in this project."))?;
        let opened = self.open.lock().unwrap().replace(id.into()).as_deref() != Some(id);
        let change = work(session.album(), &catalog, &[])?;
        let message = session
            .edit(&change.edits, Some(change.label), 1.0)
            .map_err(|e| e.to_string())?;
        Ok(Changed {
            album: session.album().clone(),
            message,
            opened,
        })
    }

    fn undo_album(&self, id: &str, redo: bool) -> Result<Changed, String> {
        let mut designs = self.designs.lock().unwrap();
        let session = designs
            .iter_mut()
            .find(|s| s.album().id == id)
            .ok_or_else(|| format!("Album {id} is not in this project."))?;
        let done = if redo {
            session.redo(2.0).map(|l| l.map(|l| format!("Redone: {l}")))
        } else {
            session.undo(2.0).map(|l| l.map(|l| format!("Undone: {l}")))
        }
        .map_err(|e| e.to_string())?;
        Ok(Changed {
            album: session.album().clone(),
            message: done,
            opened: false,
        })
    }

    fn preflight(&self, album: &str, spreads: &[u32]) -> Result<Checked, String> {
        self.delivered
            .lock()
            .unwrap()
            .push((album.into(), spreads.to_vec(), None));
        Ok(Checked {
            settings: "300 dpi, JPEG 95, sRGB".into(),
            findings: self.findings.lock().unwrap().clone(),
        })
    }

    fn export(&self, album: &str, spreads: &[u32], dest: Option<&str>) -> Result<Started, String> {
        self.delivered.lock().unwrap().push((
            album.into(),
            spreads.to_vec(),
            Some(dest.unwrap_or("default").into()),
        ));
        Ok(Started {
            job: 7,
            folder: dest
                .unwrap_or("C:/Users/me/PixAlbum Exports/Wedding/Wedding")
                .into(),
        })
    }

    fn proof(&self, album: &str) -> Result<ProofStarted, String> {
        self.delivered
            .lock()
            .unwrap()
            .push((album.into(), vec![], Some("proof".into())));
        Ok(ProofStarted {
            job: 8,
            round: 2,
            folder: "C:/Users/me/PixAlbum Exports/Wedding".into(),
        })
    }

    fn import_comments(&self, album: &str, path: &str) -> Result<String, String> {
        if !path.ends_with(".json") {
            return Err("Choose the comments file the client saved (.json).".into());
        }
        self.delivered
            .lock()
            .unwrap()
            .push((album.into(), vec![], Some(path.into())));
        Ok("3 comments (3 new) from Asha on proof 2: 1 spread approved, 1 needs changes".into())
    }

    fn client(&self, _album: &str) -> ClientNotes {
        self.client.lock().unwrap().clone()
    }

    fn sheet(&self, of: &SheetOf, width: u32) -> Result<Sheet, String> {
        self.sheets.lock().unwrap().push((of.clone(), width));
        let shown = match of {
            SheetOf::Spreads { spreads, .. } => spreads.len().min(4),
            SheetOf::Photos(photos) => photos.len().min(6),
        };
        Ok(Sheet {
            jpeg: vec![0xFF, 0xD8, 0xFF, 0xD9],
            width: width.clamp(512, 1568),
            height: 600,
            shown,
            missing: 0,
            soft: *self.soft.lock().unwrap(),
        })
    }
}
