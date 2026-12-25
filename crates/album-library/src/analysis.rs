//! Photo checks (Step 8A): measures each photo's cached preview (sharpness, exposure, noise, a
//! hash), then judges the whole shoot (issues, keep score, bursts and their best shot) and
//! stores it all in the catalog. Runs on the shared worker pool below previews, so it never
//! slows them; one pass at a time for the open project. Resumes where it stopped: a photo is
//! measured once per `ANALYSIS_VERSION`. Only the preview cache is read, never the originals.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use album_catalog::{
    Catalog, CatalogError, Measure, PendingAnalysis, Verdict, pending_analysis, save_measures,
    save_verdicts, shoot_rows,
};
use album_imaging::analysis::measure_jpeg;
use album_imaging::judge::{BRIGHT, DARK, DUP, NOISY, SOFT};
use album_jobs::{CancelToken, JobHandle, JobKind, Jobs, Pool, Priority};

use crate::analysis_shoot::{judge_shoot, measure};
use crate::cache::{CachedImage, cache_path};
use crate::{LibraryError, Result};

/// Bump whenever the measures or the thresholds change: every photo is checked again.
pub const ANALYSIS_VERSION: u32 = 1;

/// Measured photos are written in batches of this many, or after this long.
const FLUSH_EVERY: usize = 100;
const FLUSH_AFTER: Duration = Duration::from_millis(250);

/// The pool is shared with previews, which key tasks by photo id and group them by their own
/// generation. Checks use the negated id and set this bit in the group, so the two never meet.
const GROUP_BIT: u32 = 1 << 31;

/// Told the project key and how many photos are checked, after the verdicts changed.
pub type ChangeSink = Arc<dyn Fn(&str, u32) + Send + Sync>;

/// Photo checks for the open project. Cheap to clone; clones share one state.
#[derive(Clone)]
pub struct Analysis {
    pool: Arc<Pool<i64>>,
    jobs: Jobs,
    cache_dir: PathBuf,
    on_change: ChangeSink,
    state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    target: Option<Target>,
    /// Bumped on every project change. A pass from an older generation stops.
    generation: u32,
    running: bool,
    /// More photos may be ready, or times changed: look again before finishing.
    dirty: bool,
    cancel: Option<CancelToken>,
}

#[derive(Clone)]
struct Target {
    key: String,
    catalog: PathBuf,
}

#[derive(Default)]
struct Counts {
    total: usize,
    measured: usize,
    failed: HashSet<i64>,
}

impl Analysis {
    pub fn new(
        pool: Arc<Pool<i64>>,
        jobs: Jobs,
        cache_dir: PathBuf,
        on_change: ChangeSink,
    ) -> Self {
        Self {
            pool,
            jobs,
            cache_dir,
            on_change,
            state: Arc::default(),
        }
    }

    /// Switches to another project, or to none: the running pass stops and its queue is dropped.
    pub fn set_project(&self, project: Option<(String, PathBuf)>) {
        let mut st = self.lock();
        let old = st.generation;
        st.generation = old.wrapping_add(1);
        if let Some(cancel) = st.cancel.take() {
            cancel.cancel();
        }
        self.pool.cancel_group(group(old));
        st.target = project.map(|(key, catalog)| Target { key, catalog });
        st.running = false;
        st.dirty = false;
    }

    /// Checks every photo whose preview is ready and that is not checked yet, then judges the
    /// shoot again. Cheap to call often: after each batch of previews, when a project opens and
    /// after camera times change (bursts depend on them).
    pub fn ensure(&self) {
        let mut st = self.lock();
        let Some(target) = st.target.clone() else {
            return;
        };
        if st.running {
            st.dirty = true;
            return;
        }
        st.running = true;
        let generation = st.generation;
        drop(st);
        let this = self.clone();
        let spawned = thread::Builder::new()
            .name("pixalbum-analysis".into())
            .spawn(move || this.run(&target, generation));
        if spawned.is_err() {
            self.lock().running = false;
        }
    }

    /// True while a pass is measuring or judging.
    pub fn is_running(&self) -> bool {
        self.lock().running
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self, target: &Target, generation: u32) {
        let started = Instant::now();
        let mut job = None;
        let mut counts = Counts::default();
        let result = Catalog::open(&target.catalog)
            .map_err(LibraryError::from)
            .and_then(|mut c| self.passes(&mut c, target, generation, &mut job, &mut counts));
        if let Err(err) = &result {
            tracing::error!(%err, "photo checks stopped");
            self.stop(generation);
        }
        let Some(job) = job else {
            return;
        };
        let secs = started.elapsed().as_secs_f64();
        tracing::info!(
            target: "perf",
            measured = counts.measured,
            failed = counts.failed.len(),
            total_ms = started.elapsed().as_millis(),
            per_s = (counts.measured as f64 / secs.max(1e-3)).round(),
            "analysis"
        );
        match result {
            Ok(summary) => job.finish(summary),
            Err(err) => job.fail(format!("Checking photos stopped: {err}")),
        }
    }

    /// Measures until nothing is waiting, judges the shoot, and repeats while more arrived.
    /// Returns the job summary.
    fn passes(
        &self,
        catalog: &mut Catalog,
        target: &Target,
        generation: u32,
        job: &mut Option<JobHandle>,
        counts: &mut Counts,
    ) -> Result<String> {
        loop {
            let cancelled = job.as_ref().is_some_and(JobHandle::is_cancelled);
            if cancelled || self.lock().generation != generation {
                self.stop(generation);
                return Ok(format!(
                    "Checking photos stopped after {}",
                    photos(counts.measured)
                ));
            }
            self.lock().dirty = false;
            let pending: Vec<PendingAnalysis> = pending_analysis(catalog.conn(), ANALYSIS_VERSION)?
                .into_iter()
                .filter(|p| !counts.failed.contains(&p.id))
                .collect();
            if !pending.is_empty() {
                // Only now does a job appear: opening a project that is checked shows none.
                let job = job.get_or_insert_with(|| self.start_job(generation));
                self.measure(catalog, pending, generation, job, counts)?;
                continue;
            }
            let summary = self.judge(catalog, target, counts)?;
            if self.try_finish(generation) {
                return Ok(summary);
            }
        }
    }

    fn start_job(&self, generation: u32) -> JobHandle {
        let job = self.jobs.start(JobKind::Analysis, 0, "Checking photos");
        let mut st = self.lock();
        if st.generation == generation {
            st.cancel = Some(job.cancel_token());
        } else {
            job.cancel_token().cancel();
        }
        job
    }

    /// Queues these photos on the pool and stores their measures as they come.
    fn measure(
        &self,
        catalog: &mut Catalog,
        pending: Vec<PendingAnalysis>,
        generation: u32,
        job: &JobHandle,
        counts: &mut Counts,
    ) -> Result<()> {
        let (tx, rx) = mpsc::channel::<(i64, Option<Measure>)>();
        let mut queued = 0;
        for photo in pending {
            let (tx, cache, cancel) = (tx.clone(), self.cache_dir.clone(), job.cancel_token());
            let id = photo.id;
            let task = move || {
                if !cancel.is_cancelled() {
                    let _ = tx.send((id, measure_preview(&cache, &photo)));
                }
            };
            if self
                .pool
                .submit(-id, group(generation), Priority::Background, task)
            {
                queued += 1;
            }
        }
        drop(tx);
        counts.total += queued;
        job.set_total(u32::try_from(counts.total).unwrap_or(u32::MAX));

        let mut done = Vec::new();
        let mut handled = 0;
        let mut last_flush = Instant::now();
        while handled < queued {
            match rx.recv_timeout(FLUSH_AFTER) {
                Ok((id, measured)) => {
                    handled += 1;
                    match measured {
                        Some(m) => done.push((id, m)),
                        None => {
                            counts.failed.insert(id);
                        }
                    }
                    job.advance(1);
                }
                Err(RecvTimeoutError::Timeout) => {}
                // The queue was dropped: the project changed.
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if job.is_cancelled() {
                self.pool.cancel_group(group(generation));
                break;
            }
            if done.len() >= FLUSH_EVERY || last_flush.elapsed() >= FLUSH_AFTER {
                flush(catalog, &mut done, counts)?;
                last_flush = Instant::now();
            }
        }
        flush(catalog, &mut done, counts)
    }

    /// The shoot pass: stores the verdicts that changed and tells the UI. Returns the summary.
    fn judge(&self, catalog: &mut Catalog, target: &Target, counts: &Counts) -> Result<String> {
        let mut rows = shoot_rows(catalog.conn())?;
        let changed = judge_shoot(&rows);
        if !changed.is_empty() {
            let tx = catalog.begin_write()?;
            save_verdicts(&tx, &changed)?;
            tx.commit().map_err(CatalogError::from)?;
            for (id, verdict) in &changed {
                if let Some(row) = rows.iter_mut().find(|r| r.id == *id) {
                    row.verdict = *verdict;
                }
            }
            (self.on_change)(&target.key, u32::try_from(rows.len()).unwrap_or(u32::MAX));
        }
        let verdicts: Vec<Verdict> = rows.iter().map(|r| r.verdict).collect();
        Ok(summary(counts, &verdicts))
    }

    /// Ends the pass of `generation`, unless more work arrived meanwhile. Returns false when
    /// it should look again.
    fn try_finish(&self, generation: u32) -> bool {
        let mut st = self.lock();
        if st.generation != generation {
            return true;
        }
        if st.dirty {
            st.dirty = false;
            return false;
        }
        st.running = false;
        st.cancel = None;
        true
    }

    fn stop(&self, generation: u32) {
        let mut st = self.lock();
        if st.generation == generation {
            st.running = false;
            st.cancel = None;
        }
    }
}

fn group(generation: u32) -> u32 {
    GROUP_BIT | (generation & !GROUP_BIT)
}

fn flush(catalog: &mut Catalog, done: &mut Vec<(i64, Measure)>, counts: &mut Counts) -> Result<()> {
    if done.is_empty() {
        return Ok(());
    }
    let tx = catalog.begin_write()?;
    save_measures(&tx, ANALYSIS_VERSION, done)?;
    tx.commit().map_err(CatalogError::from)?;
    counts.measured += done.len();
    done.clear();
    Ok(())
}

/// Measures one photo's cached preview. None when it cannot be read.
fn measure_preview(cache: &Path, photo: &PendingAnalysis) -> Option<Measure> {
    let path = cache_path(cache, &photo.fp, CachedImage::Preview);
    let measured = std::fs::read(&path)
        .map_err(|e| e.to_string())
        .and_then(|bytes| measure_jpeg(&bytes).map_err(|e| e.to_string()));
    match measured {
        Ok(m) => Some(measure(&m)),
        Err(err) => {
            tracing::warn!(id = photo.id, %err, "could not check this photo");
            None
        }
    }
}

/// "Checked 500 photos: 12 soft, 3 dark, 40 extra shots in bursts".
fn summary(counts: &Counts, verdicts: &[Verdict]) -> String {
    let count = |bit: u8| verdicts.iter().filter(|v| v.issues & bit != 0).count();
    let parts: Vec<String> = [
        (SOFT, "soft"),
        (DARK, "dark"),
        (BRIGHT, "bright"),
        (NOISY, "noisy"),
        (DUP, "extra shots in bursts"),
    ]
    .iter()
    .filter_map(|&(bit, name)| {
        let n = count(bit);
        (n > 0).then(|| format!("{} {name}", crate::import::grouped(n as u32)))
    })
    .collect();
    let mut text = format!("Checked {}", photos(counts.measured));
    if !parts.is_empty() {
        text.push_str(": ");
        text.push_str(&parts.join(", "));
    }
    if !counts.failed.is_empty() {
        text.push_str(&format!(
            "; {} could not be read",
            photos(counts.failed.len())
        ));
    }
    text
}

fn photos(n: usize) -> String {
    let count = crate::import::grouped(u32::try_from(n).unwrap_or(u32::MAX));
    if n == 1 {
        format!("{count} photo")
    } else {
        format!("{count} photos")
    }
}

#[cfg(test)]
#[path = "analysis_tests.rs"]
mod tests;
