use std::fs;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use album_catalog::{
    Catalog, Measure, PREVIEW_READY, pending_previews, save_measures, set_preview_state, shoot_rows,
};
use album_imaging::degrade::{Degrade, degrade, textured_scene};
use album_imaging::testkit;
use album_jobs::{JobKind, JobProgress, JobState, Jobs, Pool};

use super::*;
use crate::cache::write_atomically;
use crate::{ImportOptions, import};

struct Fixture {
    _dir: tempfile::TempDir,
    catalog_path: PathBuf,
    analysis: Analysis,
    jobs: Jobs,
    progress: Receiver<JobProgress>,
    changes: Arc<Mutex<Vec<u32>>>,
    /// Photo ids in import order: A, B, C (one scene: sharp, soft, shifted), D, E (others).
    ids: Vec<i64>,
}

/// A project of five photos whose previews are in the cache. The originals have no camera
/// time, so bursts are found in import order.
fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let shoot = dir.path().join("shoot");
    fs::create_dir_all(&shoot).unwrap();
    for (i, name) in ["A", "B", "C", "D", "E"].iter().enumerate() {
        fs::write(
            shoot.join(format!("{name}.jpg")),
            testkit::jpeg(64, 48, i as u8),
        )
        .unwrap();
    }
    let catalog_path = dir.path().join("catalog.sqlite");
    let (tx, progress) = channel();
    let jobs = Jobs::new(move |p| {
        let _ = tx.send(p.clone());
    });
    let mut catalog = Catalog::open(&catalog_path).unwrap();
    let opts = ImportOptions {
        sources: vec![shoot],
        recursive: false,
        cache_dir: None,
    };
    let job = jobs.start(JobKind::Import, 0, "");
    assert_eq!(import(&mut catalog, &opts, &job, |_| {}).unwrap().added, 5);
    job.finish("");

    // The previews, as the previews job would have left them.
    let cache = dir.path().join("cache");
    let scene = textured_scene(7, 512, 384);
    let pictures = [
        scene.clone(),
        degrade(&scene, Degrade::Blur(3.0), 1),
        degrade(&scene, Degrade::Shift(6, 3), 2),
        textured_scene(8, 512, 384),
        textured_scene(9, 512, 384),
    ];
    let pending = pending_previews(catalog.conn()).unwrap();
    let ids: Vec<i64> = pending.iter().map(|p| p.id).collect();
    for (photo, picture) in pending.iter().zip(&pictures) {
        let jpeg = testkit::jpeg_from_rgb(picture.width(), picture.height(), picture.as_raw());
        write_atomically(&cache_path(&cache, &photo.fp, CachedImage::Preview), &jpeg).unwrap();
    }
    set_preview_state(catalog.conn(), &ids, PREVIEW_READY).unwrap();

    let changes = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&changes);
    let analysis = Analysis::new(
        Arc::new(Pool::new(2)),
        jobs.clone(),
        cache,
        Arc::new(move |_key: &str, analysed: u32| sink.lock().unwrap().push(analysed)),
    );
    analysis.set_project(Some(("project".into(), catalog_path.clone())));
    Fixture {
        _dir: dir,
        catalog_path,
        analysis,
        jobs,
        progress,
        changes,
        ids,
    }
}

/// Waits for the checks job to end and returns its last report.
fn ended(progress: &Receiver<JobProgress>) -> JobProgress {
    loop {
        let p = progress
            .recv_timeout(Duration::from_secs(30))
            .expect("checks job ended");
        if p.kind == JobKind::Analysis && p.state != JobState::Running {
            return p;
        }
    }
}

fn wait_idle(analysis: &Analysis) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while analysis.is_running() {
        assert!(Instant::now() < deadline, "the pass ended");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn runs(jobs: &Jobs) -> usize {
    jobs.list()
        .iter()
        .filter(|j| j.kind == JobKind::Analysis)
        .count()
}

#[test]
fn checks_every_photo_and_names_the_best_of_the_burst() {
    let f = fixture();
    f.analysis.ensure();
    let done = ended(&f.progress);
    assert_eq!(done.state, JobState::Done);
    assert_eq!((done.done, done.total), (5, 5));
    assert!(
        done.message.starts_with("Checked 5 photos"),
        "{}",
        done.message
    );
    assert!(
        done.message.contains("2 extra shots in bursts"),
        "{}",
        done.message
    );
    wait_idle(&f.analysis);

    let catalog = Catalog::open(&f.catalog_path).unwrap();
    let rows = shoot_rows(catalog.conn()).unwrap();
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r.verdict.score.is_some()));
    let verdict = |i: usize| rows.iter().find(|r| r.id == f.ids[i]).unwrap().verdict;
    let (a, b, c) = (verdict(0), verdict(1), verdict(2));
    // A and C are both sharp (C is A moved a little): either may lead, never the soft B.
    let best = a.group.unwrap();
    assert!(
        best == f.ids[0] || best == f.ids[2],
        "a sharp shot leads the burst"
    );
    assert_eq!((b.group, c.group), (Some(best), Some(best)));
    assert_eq!(
        [a, c].iter().filter(|v| v.issues & DUP == 0).count(),
        1,
        "one of them is the best"
    );
    assert_ne!(b.issues & DUP, 0);
    assert_ne!(b.issues & SOFT, 0, "the blurred shot is soft");
    assert_eq!((verdict(3).group, verdict(4).group), (None, None));
    assert_eq!(*f.changes.lock().unwrap(), [5]);

    // Opening the project again: nothing to measure, nothing changed, no job.
    f.analysis
        .set_project(Some(("project".into(), f.catalog_path.clone())));
    f.analysis.ensure();
    wait_idle(&f.analysis);
    assert_eq!(runs(&f.jobs), 1);
    assert_eq!(f.changes.lock().unwrap().len(), 1);
}

#[test]
fn measures_only_what_is_missing_or_from_an_older_version() {
    let f = fixture();
    let catalog = Catalog::open(&f.catalog_path).unwrap();
    let stored = Measure {
        acuity: 0.4,
        luma: 0.5,
        highlights: 0.8,
        hash: 1,
        ..Measure::default()
    };
    // A and B were checked before a restart; C by an older analysis.
    save_measures(
        catalog.conn(),
        ANALYSIS_VERSION,
        &[(f.ids[0], stored), (f.ids[1], stored)],
    )
    .unwrap();
    save_measures(catalog.conn(), ANALYSIS_VERSION - 1, &[(f.ids[2], stored)]).unwrap();

    f.analysis.ensure();
    let done = ended(&f.progress);
    assert_eq!((done.done, done.total), (3, 3));
    wait_idle(&f.analysis);
    let rows = shoot_rows(catalog.conn()).unwrap();
    let row = |i: usize| rows.iter().find(|r| r.id == f.ids[i]).unwrap();
    assert_eq!(row(0).measure, stored, "kept, not measured again");
    assert_ne!(row(2).measure, stored, "measured again");
}

#[test]
fn a_missing_preview_is_reported_and_the_rest_are_checked() {
    let f = fixture();
    let catalog = Catalog::open(&f.catalog_path).unwrap();
    let fp: String = catalog
        .conn()
        .query_row("SELECT fp FROM photos WHERE id = ?1", [f.ids[4]], |r| {
            r.get(0)
        })
        .unwrap();
    let cache = f.analysis.cache_dir.clone();
    fs::remove_file(cache_path(&cache, &fp, CachedImage::Preview)).unwrap();

    f.analysis.ensure();
    let done = ended(&f.progress);
    assert!(
        done.message.contains("1 photo could not be read"),
        "{}",
        done.message
    );
    wait_idle(&f.analysis);
    assert_eq!(shoot_rows(catalog.conn()).unwrap().len(), 4);
}

#[test]
fn groups_never_meet_preview_groups() {
    assert_ne!(group(0), 0);
    assert_ne!(group(5), 5);
    assert_eq!(group(GROUP_BIT | 3), group(3));
}
