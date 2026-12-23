//! Background work for PixAlbum.
//!
//! - [`Pool`]: worker threads that run per-photo tasks by priority (on-screen photos first).
//! - [`Jobs`]: user-visible jobs such as an import, with throttled progress and cancel.
//!
//! Durable state lives in the catalog (e.g. `photos.preview_state`), not here: after a restart
//! the library re-queues whatever is unfinished.

mod cancel;
mod job;
mod pool;

pub use cancel::CancelToken;
pub use job::{JobHandle, JobKind, JobProgress, JobState, Jobs};
pub use pool::{Key, Pool, Priority, Task, default_threads};
