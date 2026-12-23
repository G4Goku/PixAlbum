//! Imports a folder into a scratch project without the app, then makes its previews, and prints
//! how long each part took. The source folder is only read; everything is written under
//! `<scratch>`. For the performance pass and for seeding test projects.
//!
//! `cargo run --release -p album-library --example import_bench -- <photos folder> <scratch folder> [--no-previews]`

use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use album_catalog::Project;
use album_jobs::{JobKind, JobState, Jobs, Pool, default_threads};
use album_library::{ImportOptions, Previews, import};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(source), Some(scratch)) = (args.first(), args.get(1)) else {
        eprintln!("usage: import_bench <photos folder> <scratch folder> [--no-previews]");
        std::process::exit(2);
    };
    let previews_too = !args.iter().any(|a| a == "--no-previews");
    let scratch = PathBuf::from(scratch);
    let cache_dir = scratch.join("cache");
    let project_dir = scratch.join("Bench.pxa");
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
        return;
    }

    let first = Arc::new(Mutex::new(None::<Duration>));
    let seen = Arc::clone(&first);
    let start = Instant::now();
    let previews = Previews::new(
        Arc::new(Pool::new(default_threads())),
        jobs.clone(),
        cache_dir,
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
}
