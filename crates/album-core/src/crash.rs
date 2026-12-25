//! Crash traces: a panic hook that appends the panic's message, place and backtrace to
//! `crash.log` in the log folder, written at once, so a crash in the release build (which has
//! no console) still leaves a trace. The default hook runs after it.

use std::backtrace::Backtrace;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The file the hook appends to, in the log folder.
pub const CRASH_FILE: &str = "crash.log";
/// Past this size the file becomes `crash.old.log` (one kept) before the next entry.
pub const MAX_CRASH_BYTES: u64 = 1 << 20;
const MAX_TRACE_LINES: usize = 60;

/// Sets the hook for the whole process. `version` goes into each entry.
pub fn install_panic_hook(log_dir: &Path, version: &str) {
    let path = log_dir.join(CRASH_FILE);
    let version = version.to_owned();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let report = panic_report(
            info,
            &version,
            thread.name().unwrap_or("unnamed"),
            &utc_now(),
        );
        let trace = Backtrace::force_capture().to_string();
        let trace: Vec<&str> = trace.lines().take(MAX_TRACE_LINES).collect();
        // Never panic inside the hook: a failed write only loses this entry.
        let _ = append(&path, &format!("{report}\n{}\n\n", trace.join("\n")));
        tracing::error!("{report}");
        previous(info);
    }));
}

/// One entry's head: time, version, thread, place and message.
pub fn panic_report(info: &PanicHookInfo, version: &str, thread: &str, time: &str) -> String {
    let message = info
        .payload()
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| info.payload().downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "(no message)".to_owned());
    let place = info
        .location()
        .map(|l| format!("{}:{}", l.file(), l.line()))
        .unwrap_or_else(|| "unknown place".to_owned());
    format!("{time} PixAlbum {version} panicked on thread {thread:?} at {place}: {message}")
}

fn append(path: &Path, text: &str) -> std::io::Result<()> {
    if fs::metadata(path).is_ok_and(|m| m.len() > MAX_CRASH_BYTES) {
        fs::rename(path, old_path(path))?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(text.as_bytes())?;
    file.flush()
}

fn old_path(path: &Path) -> PathBuf {
    path.with_file_name("crash.old.log")
}

/// Now in UTC as "2026-12-25T06:30:00Z".
fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    utc_text(secs)
}

/// Seconds since 1970 as an RFC 3339 UTC time (days to a civil date, Howard Hinnant's method).
fn utc_text(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rest = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_text_gives_civil_dates() {
        assert_eq!(utc_text(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_text(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc_text(1_798_195_845), "2026-12-25T10:50:45Z");
    }
}
