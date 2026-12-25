//! Imports a folder into a scratch project without the app, then makes its previews and checks
//! the photos (sharpness, exposure, noise, bursts), and prints how long each part took. The source folder is only read; everything is written under
//! `<scratch>`. For the performance pass and for seeding test projects.
//!
//! Last it reopens the project and lists every photo, as the app does when a project opens.
//!
//! `cargo run --release -p album-library --example import_bench -- <photos folder> <scratch folder> [--no-previews | --reopen]`
//!
//! `--reopen` only times the reopen of an existing scratch project.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use album_catalog::{PhotoSort, Project, analysis_counts, list_photos};
use album_jobs::{JobKind, JobState, Jobs, Pool, default_threads};
use album_library::{ANALYSIS_VERSION, Analysis, ImportOptions, Previews, import};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(source), Some(scratch)) = (args.first(), args.get(1)) else {
        eprintln!(
            "usage: import_bench <photos folder> <scratch folder> [--no-previews | --reopen]"
        );
        std::process::exit(2);
    };
    let previews_too = !args.iter().any(|a| a == "--no-previews");
    let scratch = PathBuf::from(scratch);
    let cache_dir = scratch.join("cache");
    let project_dir = scratch.join("Bench.pxa");
    if args.iter().any(|a| a == "--reopen") {
        reopen(&project_dir);
        return;
    }
    let mut project = if project_dir.is_dir() {
        Project::open(&project_dir)
    } else {
        Project::create(&scratch, "Bench")
    }
    .expect("open the scratch project");

    let (tx, ended) = channel();
    let jobs = Jobs::new(move |p| {
        if p.state != JobState::Running {
            let _ = tx.send(p.clone());
        }
    });

    let start = Instant::now();
    let job = jobs.start(JobKind::Import, 0, "");
    let opts = ImportOptions {
        sources: vec![PathBuf::from(source)],
        recursive: true,
        cache_dir: Some(cache_dir.clone()),
    };
    let summary = import(project.catalog_mut(), &opts, &job, |_| {}).expect("import");
    job.finish(summary.message());
    println!(
        "import: {} in {:.1} s",
        summary.message(),
        start.elapsed().as_secs_f64()
    );
    if !previews_too {
        drop(project);
        reopen(&project_dir);
        return;
    }

    let first = Arc::new(Mutex::new(None::<Duration>));
    let seen = Arc::clone(&first);
    let start = Instant::now();
    let pool = Arc::new(Pool::new(default_threads()));
    let previews = Previews::new(
        Arc::clone(&pool),
        jobs.clone(),
        cache_dir.clone(),
        Arc::new(move |_: &str, _: &[i64]| {
            seen.lock().unwrap().get_or_insert(start.elapsed());
        }),
    );
    previews.set_project(Some(("bench".into(), project.catalog_path())));
    previews.ensure();
    let end = loop {
        let p = ended.recv().expect("the previews job ends");
        if p.kind == JobKind::Previews {
            break p;
        }
    };
    let first = first.lock().unwrap().map_or(0, |d| d.as_millis());
    println!(
        "previews: {} in {:.1} s (first batch after {first} ms, {} threads)",
        end.message,
        start.elapsed().as_secs_f64(),
        default_threads(),
    );
    check(&project, pool, jobs, cache_dir, &ended);
    drop(project);
    reopen(&project_dir);
}

/// Checks every photo from its preview, after previews are all made, as the app does.
fn check(
    project: &Project,
    pool: Arc<Pool<i64>>,
    jobs: Jobs,
    cache_dir: PathBuf,
    ended: &std::sync::mpsc::Receiver<album_jobs::JobProgress>,
) {
    let start = Instant::now();
    let analysis = Analysis::new(pool, jobs, cache_dir, Arc::new(|_: &str, _: u32| {}));
    analysis.set_project(Some(("bench".into(), project.catalog_path())));
    analysis.ensure();
    let end = loop {
        let p = ended.recv().expect("the checks job ends");
        if p.kind == JobKind::Analysis {
            break p;
        }
    };
    let secs = start.elapsed().as_secs_f64();
    let counts = analysis_counts(project.catalog().conn(), ANALYSIS_VERSION).expect("counts");
    println!(
        "checks: {} in {secs:.1} s ({:.0} photos/s; {} checked, {} waiting)",
        end.message,
        f64::from(end.done) / secs,
        counts.analysed,
        counts.waiting,
    );
}

/// Opens the project and lists all its photos by time, the work behind the first grid after
/// opening, and prints how long each part took.
fn reopen(project_dir: &Path) {
    let start = Instant::now();
    let project = Project::open(project_dir).expect("reopen the scratch project");
    let opened = start.elapsed();
    let listed = Instant::now();
    let photos =
        list_photos(project.catalog().conn(), "", PhotoSort::Time, false).expect("list photos");
    println!(
        "reopen: open {} ms + list {} photos {} ms",
        opened.as_millis(),
        photos.ids.len(),
        listed.elapsed().as_millis()
    );
}
