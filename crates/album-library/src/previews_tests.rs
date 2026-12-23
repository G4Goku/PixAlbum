use std::fs;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use album_catalog::{Catalog, preview_key};
use album_imaging::testkit::{self, ExifSpec};
use album_jobs::{JobKind, JobProgress, JobState, Jobs, Pool};

use super::*;
use crate::{ImportOptions, import};

struct Fixture {
    dir: tempfile::TempDir,
    previews: Previews,
    jobs: Jobs,
    progress: Receiver<JobProgress>,
    ready: Arc<Mutex<Vec<i64>>>,
}

/// A project with three imported photos (one turned on its side) and a preview service for it.
fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let shoot = dir.path().join("shoot");
    fs::create_dir_all(&shoot).unwrap();
    let side = ExifSpec {
        orientation: Some(6),
        ..ExifSpec::default()
    };
    fs::write(shoot.join("A.jpg"), testkit::jpeg(300, 200, 1)).unwrap();
    fs::write(
        shoot.join("B.jpg"),
        testkit::with_exif(&testkit::jpeg(300, 200, 2), &side),
    )
    .unwrap();
    fs::write(shoot.join("C.jpg"), testkit::jpeg(300, 200, 3)).unwrap();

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
    assert_eq!(import(&mut catalog, &opts, &job, |_| {}).unwrap().added, 3);
    job.finish("");

    let ready = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&ready);
    let previews = Previews::new(
        Arc::new(Pool::new(2)),
        jobs.clone(),
        dir.path().join("cache"),
        Arc::new(move |_key: &str, ids: &[i64]| sink.lock().unwrap().extend_from_slice(ids)),
    );
    previews.set_project(Some(("project".into(), catalog_path)));
    Fixture {
        dir,
        previews,
        jobs,
        progress,
        ready,
    }
}

/// Waits for the previews job to end and returns its last report.
fn ended(progress: &Receiver<JobProgress>) -> JobProgress {
    loop {
        let p = progress
            .recv_timeout(Duration::from_secs(30))
            .expect("previews job ended");
        if p.kind == JobKind::Previews && p.state != JobState::Running {
            return p;
        }
    }
}

fn state(f: &Fixture, id: i64) -> u8 {
    let catalog = Catalog::open(&f.dir.path().join("catalog.sqlite")).unwrap();
    preview_key(catalog.conn(), id).unwrap().unwrap().1
}

#[test]
fn makes_previews_for_every_photo() {
    let f = fixture();
    f.previews.ensure();
    let end = ended(&f.progress);
    assert_eq!(end.state, JobState::Done);
    assert_eq!(end.message, "Previews ready for 3 photos");
    assert_eq!((end.done, end.total), (3, 3));

    let mut ready = f.ready.lock().unwrap().clone();
    ready.sort_unstable();
    assert_eq!(ready, [1, 2, 3]);
    let catalog = Catalog::open(&f.dir.path().join("catalog.sqlite")).unwrap();
    for id in 1..=3 {
        let (fp, state) = preview_key(catalog.conn(), id).unwrap().unwrap();
        assert_eq!(state, PREVIEW_READY);
        let cache = f.dir.path().join("cache");
        assert!(cache_path(&cache, &fp, CachedImage::Preview).is_file());
        assert!(cache_path(&cache, &fp, CachedImage::Thumb).is_file());
    }
    // B is stored sideways: its preview is upright (portrait).
    let (fp, _) = preview_key(catalog.conn(), 2).unwrap().unwrap();
    let bytes = fs::read(cache_path(
        &f.dir.path().join("cache"),
        &fp,
        CachedImage::Preview,
    ));
    let preview = image::load_from_memory(&bytes.unwrap()).unwrap();
    assert_eq!((preview.width(), preview.height()), (200, 300));
}

#[test]
fn a_missing_original_is_reported_once_not_retried_forever() {
    let f = fixture();
    fs::remove_file(f.dir.path().join("shoot").join("C.jpg")).unwrap();
    f.previews.ensure();
    let end = ended(&f.progress);
    assert_eq!(end.state, JobState::Done);
    assert_eq!(
        end.message,
        "Previews ready for 2 photos, 1 photo could not be read"
    );
    assert_eq!(state(&f, 3), 0);
}

#[test]
fn one_pass_at_a_time_and_none_without_a_project() {
    let f = fixture();
    f.previews.ensure();
    f.previews.ensure();
    ended(&f.progress);
    let runs = f
        .jobs
        .list()
        .iter()
        .filter(|j| j.kind == JobKind::Previews)
        .count();
    assert_eq!(runs, 1);

    f.previews.set_project(None);
    f.previews.ensure();
    let runs = f
        .jobs
        .list()
        .iter()
        .filter(|j| j.kind == JobKind::Previews)
        .count();
    assert_eq!(runs, 1, "no project, no new pass");
}

#[test]
fn a_finished_project_shows_no_previews_job() {
    let f = fixture();
    f.previews.ensure();
    ended(&f.progress);

    f.previews.ensure();
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while f.previews.is_running() {
        assert!(
            std::time::Instant::now() < deadline,
            "the quiet check ended"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let runs = f
        .jobs
        .list()
        .iter()
        .filter(|j| j.kind == JobKind::Previews)
        .count();
    assert_eq!(runs, 1, "nothing to do: no second job");
}
