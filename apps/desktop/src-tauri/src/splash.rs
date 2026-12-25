//! Startup flow: the frameless `splash` window (public/splash.html) shows first; the hidden
//! `main` window appears once the UI calls `app_ready`, or after a timeout as a safety net.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

/// Keep the splash up at least this long so it never just flashes.
const MIN_VISIBLE: Duration = Duration::from_millis(500);
/// Show the main window anyway if the UI never reports ready.
const FALLBACK: Duration = Duration::from_secs(15);
/// Time for the progress bar to reach 100 % before the splash closes.
const FINISH_ANIMATION: Duration = Duration::from_millis(350);

struct SplashState {
    shown_at: Instant,
    done: AtomicBool,
}

pub fn start(app: &AppHandle) {
    app.manage(SplashState {
        shown_at: Instant::now(),
        done: AtomicBool::new(false),
    });
    // Windows opens a new window behind the active app when the launch came from a background
    // process (e.g. a terminal); focusing it brings the splash to the front like the main window.
    if let Some(splash) = app.get_webview_window("splash") {
        let _ = splash.set_focus();
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FALLBACK);
        if !app.state::<SplashState>().done.load(Ordering::SeqCst) {
            tracing::warn!("UI did not report ready in time; showing the main window");
            finish(&app);
        }
    });
}

/// Sets the splash progress bar (0..1) and status line, if the splash is still open.
pub fn progress(app: &AppHandle, value: f32, text: &str) {
    if let Some(splash) = app.get_webview_window("splash") {
        let text = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());
        let _ = splash.eval(format!(
            "window.pixSplash && window.pixSplash.set({value}, {text})"
        ));
    }
}

/// Completes the progress bar, then shows the main window and closes the splash. Idempotent.
pub fn finish(app: &AppHandle) {
    let state = app.state::<SplashState>();
    if state.done.swap(true, Ordering::SeqCst) {
        return;
    }
    progress(app, 1.0, "Ready");
    tracing::info!(target: "perf", "UI ready after {} ms", state.shown_at.elapsed().as_millis());
    let wait = MIN_VISIBLE.saturating_sub(state.shown_at.elapsed()) + FINISH_ANIMATION;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(wait);
        if let Some(main) = app.get_webview_window("main") {
            let _ = main.show();
            let _ = main.set_focus();
        }
        if let Some(splash) = app.get_webview_window("splash") {
            let _ = splash.close();
        }
        tracing::info!("main window shown");
    });
}
