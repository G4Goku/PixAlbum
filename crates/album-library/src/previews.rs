//! Previews: makes the 2048 px preview and 256 px thumbnail of every photo that lacks them, on
//! the shared worker pool, photos on screen first. One pass runs at a time for the open project;
//! photos imported while it runs are picked up before it ends. Originals are only read.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use album_catalog::{
    Catalog, CatalogError, PREVIEW_READY, PendingPreview, pending_previews, set_preview_state,
};
use album_jobs::{CancelToken, JobHandle, JobKind, Jobs, Pool, Priority};

use crate::cache::{CachedImage, cache_path, write_atomically};
use crate::{LibraryError, Result};

/// Finished photos are written to the catalog in batches of this many, or after this long.
const FLUSH_EVERY: usize = 100;
const FLUSH_AFTER: Duration = Duration::from_millis(250);

/// Told the project key and the ids whose previews just became ready.
pub type ReadySink = Arc<dyn Fn(&str, &[i64]) + Send + Sync>;

/// Preview making for the open project. Cheap to clone; clones share one state.
#[derive(Clone)]
pub struct Previews {
    pool: Arc<Pool<i64>>,
    jobs: Jobs,
    cache_dir: PathBuf,
    on_ready: ReadySink,
    state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    target: Option<Target>,
    /// Bumped on every project change. A pass from an older generation stops.
    generation: u32,
    running: bool,
    /// More photos may need previews: look again before finishing.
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
    made: usize,
    failed: HashSet<i64>,
    /// When this run started, and how long until its first previews were ready (for the log).
    started: Option<Instant>,
    first: Option<Duration>,
}

impl Previews {
    pub fn new(pool: Arc<Pool<i64>>, jobs: Jobs, cache_dir: PathBuf, on_ready: ReadySink) -> Self {
        Self {
            pool,
            jobs,
            cache_dir,
            on_ready,
            state: Arc::default(),
        }
    }

    /// Switches to another project, or to none: the running pass stops and its queue is dropped.
    /// `key` names the project in ready reports; `catalog` is its database file.
    pub fn set_project(&self, project: Option<(String, PathBuf)>) {
        let mut st = self.lock();
        let old = st.generation;
        st.generation = old.wrapping_add(1);
        if let Some(cancel) = st.cancel.take() {
            cancel.cancel();
        }
        self.pool.cancel_group(old);
        st.target = project.map(|(key, catalog)| Target { key, catalog });
        st.running = false;
        st.dirty = false;
    }

    /// Makes previews for every photo of the open project that lacks them. Cheap to call often:
    /// after each import batch and when a project opens.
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
            .name("pixalbum-previews".into())
            .spawn(move || this.run(&target, generation));
        if spawned.is_err() {
            self.lock().running = false;
        }
    }

    /// Puts these photos (the ones on screen) at the front of the queue.
    pub fn prioritize(&self, ids: &[i64]) {
        self.pool.set_visible(ids);
    }

    /// True while a pass is looking for or making previews.
    pub fn is_running(&self) -> bool {
        self.lock().running
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self, target: &Target, generation: u32) {
        let catalog = Catalog::open(&target.catalog).map_err(LibraryError::from);
        let mut catalog = match catalog.and_then(|c| Ok((self.has_work(&c, generation)?, c))) {
            Ok((true, catalog)) => catalog,
            Ok((false, _)) => return,
            Err(err) => {
                tracing::error!(%err, "could not look for photos without previews");
                self.stop(generation);
                return;
            }
        };
        // Only now does a job appear in the status bar: opening a finished project shows none.
        let job = self.jobs.start(JobKind::Previews, 0, "Making previews");
        {
            let mut st = self.lock();
            if st.generation == generation {
                st.cancel = Some(job.cancel_token());
            } else {
                job.cancel_token().cancel();
            }
        }
        let started = Instant::now();
        let mut counts = Counts {
            started: Some(started),
            ..Counts::default()
        };
        let result = self.passes(&mut catalog, target, generation, &job, &mut counts);
        tracing::info!(
            target: "perf",
            made = counts.made,
            first_ms = counts.first.map(|d| d.as_millis()),
            total_ms = started.elapsed().as_millis(),
            "previews"
        );
        match result {
            Ok(()) => job.finish(summary(&counts, job.is_cancelled())),
            Err(err) => {
                tracing::error!(%err, "previews stopped");
                self.stop(generation);
                job.fail(format!("Previews stopped: {err}"));
            }
        }
    }

    /// True once some photo needs previews; false (and the pass ended) when none does.
    fn has_work(&self, catalog: &Catalog, generation: u32) -> Result<bool> {
        loop {
            self.lock().dirty = false;
            if !pending_previews(catalog.conn())?.is_empty() {
                return Ok(true);
            }
            if self.try_finish(generation) {
                return Ok(false);
            }
        }
    }

    /// Runs passes until no photo needs a preview, the job is cancelled or the project changes.
    fn passes(
        &self,
        catalog: &mut Catalog,
        target: &Target,
        generation: u32,
        job: &JobHandle,
        counts: &mut Counts,
    ) -> Result<()> {
        loop {
            if job.is_cancelled() || self.lock().generation != generation {
                self.stop(generation);
                return Ok(());
            }
            let handled = self.pass(catalog, target, generation, job, counts)?;
            if handled == 0 && self.try_finish(generation) {
                return Ok(());
            }
        }
    }

    /// Ends the pass of `generation`, unless more photos arrived meanwhile (`ensure` was called
    /// during it). Returns false when it should look again.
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

    /// One look at the catalog: queues every photo still without previews and waits for them.
    /// Returns how many were handled.
    fn pass(
        &self,
        catalog: &mut Catalog,
        target: &Target,
        generation: u32,
        job: &JobHandle,
        counts: &mut Counts,
    ) -> Result<usize> {
        self.lock().dirty = false;
        let pending: Vec<PendingPreview> = pending_previews(catalog.conn())?
            .into_iter()
            .filter(|p| !counts.failed.contains(&p.id))
            .collect();
        if pending.is_empty() {
            return Ok(0);
        }
        let (tx, rx) = mpsc::channel::<(i64, bool)>();
        let mut queued = 0;
        for photo in pending {
            let (tx, cache, cancel) = (tx.clone(), self.cache_dir.clone(), job.cancel_token());
            let id = photo.id;
            let task = move || {
                if !cancel.is_cancelled() {
                    let _ = tx.send((id, make(&cache, &photo)));
                }
            };
            if self.pool.submit(id, generation, Priority::Thumbnail, task) {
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
                Ok((id, made)) => {
                    handled += 1;
                    if made {
                        done.push(id);
                    } else {
                        counts.failed.insert(id);
                    }
                    job.advance(1);
                }
                Err(RecvTimeoutError::Timeout) => {}
                // The queue was dropped: the project changed.
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if job.is_cancelled() {
                self.pool.cancel_group(generation);
                break;
            }
            if done.len() >= FLUSH_EVERY || last_flush.elapsed() >= FLUSH_AFTER {
                self.flush(catalog, target, &mut done, counts)?;
                last_flush = Instant::now();
            }
        }
        self.flush(catalog, target, &mut done, counts)?;
        Ok(handled)
    }

    fn flush(
        &self,
        catalog: &mut Catalog,
        target: &Target,
        done: &mut Vec<i64>,
        counts: &mut Counts,
    ) -> Result<()> {
        if done.is_empty() {
            return Ok(());
        }
        let tx = catalog.begin_write()?;
        set_preview_state(&tx, done, PREVIEW_READY)?;
        tx.commit().map_err(CatalogError::from)?;
        counts.made += done.len();
        if counts.first.is_none() {
            counts.first = counts.started.map(|t| t.elapsed());
        }
        (self.on_ready)(&target.key, done);
        done.clear();
        Ok(())
    }

    /// Marks the pass of `generation` as ended, if it is still the current one.
    fn stop(&self, generation: u32) {
        let mut st = self.lock();
        if st.generation == generation {
            st.running = false;
            st.cancel = None;
        }
    }
}

/// Renders one photo into the cache. Images already cached (the same photo in another project)
/// are reused. Returns false when the photo could not be read.
fn make(cache: &Path, photo: &PendingPreview) -> bool {
    let preview = cache_path(cache, &photo.fp, CachedImage::Preview);
    let thumb = cache_path(cache, &photo.fp, CachedImage::Thumb);
    if preview.is_file() && thumb.is_file() {
        return true;
    }
    let written = album_imaging::render(&photo.path, photo.orientation)
        .map_err(|e| e.to_string())
        .and_then(|r| {
            write_atomically(&preview, &r.preview)
                .and_then(|()| write_atomically(&thumb, &r.thumb))
                .map_err(|e| e.to_string())
        });
    if let Err(err) = &written {
        tracing::warn!(id = photo.id, %err, "no preview for this photo");
    }
    written.is_ok()
}

fn summary(counts: &Counts, cancelled: bool) -> String {
    let failed = counts.failed.len();
    let mut text = if cancelled {
        format!("Previews stopped after {}", photos(counts.made))
    } else {
        format!("Previews ready for {}", photos(counts.made))
    };
    if failed > 0 {
        text.push_str(&format!(", {} could not be read", photos(failed)));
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
#[path = "previews_tests.rs"]
mod tests;
