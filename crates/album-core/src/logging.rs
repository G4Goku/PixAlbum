//! Logging: human-readable lines on stdout plus a daily rolling file in the app's log folder.
//! Level comes from `PIXALBUM_LOG` (e.g. `debug`, `album_core=trace`), default `info`, with the
//! MCP library's per-call lines left out.

use std::path::Path;

use tracing_appender::{non_blocking::WorkerGuard, rolling};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

use crate::{Error, Result};

/// Keeps the file writer alive. Hold it for the app's lifetime, or buffered lines are lost.
pub struct LogGuard(#[allow(dead_code)] WorkerGuard);

pub fn init(log_dir: &Path, file_prefix: &str) -> Result<LogGuard> {
    std::fs::create_dir_all(log_dir)?;
    let appender = rolling::Builder::new()
        .rotation(rolling::Rotation::DAILY)
        .filename_prefix(file_prefix)
        .filename_suffix("log")
        .max_log_files(14)
        .build(log_dir)
        .map_err(Error::internal)?;
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let filter = EnvFilter::try_from_env("PIXALBUM_LOG")
        .unwrap_or_else(|_| EnvFilter::new("info,rmcp=warn"));
    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_target(false))
        .with(fmt::layer().with_ansi(false).with_writer(writer))
        .try_init()
        .map_err(Error::internal)?;
    Ok(LogGuard(guard))
}
