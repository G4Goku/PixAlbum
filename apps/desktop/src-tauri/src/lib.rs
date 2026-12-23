//! PixAlbum desktop shell: a thin Tauri layer over the `album-*` crates.

mod commands;
mod events;
mod splash;
mod state;

use album_catalog::RecentList;
use album_jobs::Jobs;
use commands::{app as app_cmd, jobs, library, project};
use events::{JobProgressEvent, LibraryChangedEvent};
use tauri::Manager;
use tauri_specta::{Builder, Event, collect_commands, collect_events};

/// Where the generated TypeScript bindings live (`@pixalbum/bindings`).
pub const BINDINGS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../packages/bindings/src/bindings.ts"
);

/// Every command the UI can call and every event it can hear. Adding one here also adds it to
/// the TS bindings.
pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            app_cmd::app_info,
            app_cmd::app_ready,
            app_cmd::open_log_folder,
            project::project_create,
            project::project_open,
            project::project_current,
            project::project_close,
            project::project_recent,
            project::project_forget,
            project::project_default_parent,
            jobs::jobs_list,
            jobs::job_cancel,
            library::import_start,
        ])
        .events(collect_events![JobProgressEvent, LibraryChangedEvent])
}

/// Writes `packages/bindings/src/bindings.ts`.
pub fn export_bindings(builder: &Builder<tauri::Wry>) -> Result<(), String> {
    builder
        .export(specta_typescript::Typescript::default(), BINDINGS_PATH)
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();
    #[cfg(debug_assertions)]
    if let Err(err) = export_bindings(&builder) {
        eprintln!("could not export TS bindings: {err}");
    }

    tauri::Builder::default()
        // Must be the first plugin: a second launch focuses the running app instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.unminimize();
                let _ = main.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app)?;
            let log_dir = app.path().app_log_dir()?;
            let guard = album_core::logging::init(&log_dir, "pixalbum")?;
            app.manage(guard);
            tracing::info!(version = %app.package_info().version, "PixAlbum starting");
            let recent_file = app.path().app_config_dir()?.join("recent-projects.json");
            let handle = app.handle().clone();
            let jobs = Jobs::new(move |progress| {
                if let Err(err) = JobProgressEvent(progress.clone()).emit(&handle) {
                    tracing::warn!(%err, "could not send job progress to the UI");
                }
            });
            app.manage(state::AppState::new(RecentList::load(recent_file), jobs));
            splash::start(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running PixAlbum");
}

#[cfg(test)]
mod tests {
    /// Regenerates the TS bindings; CI fails if the committed file differs afterwards.
    #[test]
    fn export_ts_bindings() {
        super::export_bindings(&super::specta_builder()).unwrap();
        let ts = std::fs::read_to_string(super::BINDINGS_PATH).unwrap();
        assert!(ts.contains("appInfo") && ts.contains("appReady") && ts.contains("projectOpen"));
    }
}
