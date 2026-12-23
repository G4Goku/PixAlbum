//! PixAlbum desktop shell: a thin Tauri layer over the `album-*` crates.

mod commands;
mod events;
mod mcp;
mod protocol;
mod splash;
mod state;

use std::sync::Arc;

use album_catalog::{RecentList, SettingsFile};
use album_jobs::{Jobs, Pool, default_threads};
use album_library::{Previews, SidecarWriter};
use commands::{
    app as app_cmd, cameras, files, jobs, library, marks, mcp as mcp_cmd, photos, project,
};
use events::{
    FilesCheckedEvent, JobProgressEvent, LibraryChangedEvent, MarksChangedEvent,
    PreviewsReadyEvent, SidecarProblemEvent,
};
use mcp::McpServer;
use state::AppState;
use tauri::{AppHandle, Manager};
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
            app_cmd::perf_note,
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
            library::thumbs_prioritize,
            photos::photos_list,
            photos::photo_details,
            photos::photos_match_names,
            photos::photos_add_keyword,
            marks::photos_mark,
            marks::marks_undo,
            marks::marks_redo,
            cameras::cameras_list,
            cameras::camera_set_offset,
            cameras::cameras_match,
            files::files_check,
            files::files_relink,
            app_cmd::settings_get,
            app_cmd::settings_set,
            mcp_cmd::mcp_info,
            mcp_cmd::mcp_set_enabled,
            mcp_cmd::mcp_new_token,
        ])
        .events(collect_events![
            JobProgressEvent,
            LibraryChangedEvent,
            FilesCheckedEvent,
            PreviewsReadyEvent,
            MarksChangedEvent,
            SidecarProblemEvent
        ])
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
            app.manage(app_state(app.handle())?);
            app.manage(McpServer::new(
                app.path().app_config_dir()?.join("mcp.json"),
            ));
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                handle.state::<McpServer>().start(&handle).await;
            });
            splash::start(app.handle());
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol(protocol::SCHEME, |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            // Off the webview thread: reading a preview must never stall the window.
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(protocol::respond(&app, &request));
            });
        })
        .run(tauri::generate_context!())
        .expect("error while running PixAlbum");
}

/// Recent projects, settings, background jobs (reported to the UI), preview making on a shared
/// pool, and the XMP sidecar writer.
fn app_state(app: &AppHandle) -> tauri::Result<AppState> {
    let config_dir = app.path().app_config_dir()?;
    let recent_file = config_dir.join("recent-projects.json");
    let cache_dir = app.path().app_cache_dir()?.join("previews");
    let handle = app.clone();
    let jobs = Jobs::new(move |progress| {
        if let Err(err) = JobProgressEvent(progress.clone()).emit(&handle) {
            tracing::warn!(%err, "could not send job progress to the UI");
        }
    });
    let handle = app.clone();
    let on_ready = Arc::new(move |project: &str, ids: &[i64]| {
        let event = PreviewsReadyEvent {
            project: project.to_owned(),
            ids: ids
                .iter()
                .filter_map(|&id| u32::try_from(id).ok())
                .collect(),
        };
        if let Err(err) = event.emit(&handle) {
            tracing::warn!(%err, "could not tell the UI about new previews");
        }
    });
    let pool = Arc::new(Pool::new(default_threads()));
    let previews = Previews::new(pool, jobs.clone(), cache_dir.clone(), on_ready);
    let handle = app.clone();
    let sidecars = SidecarWriter::start(Arc::new(move |failed: usize, why: &str| {
        let event = SidecarProblemEvent {
            failed: u32::try_from(failed).unwrap_or(u32::MAX),
            message: why.to_owned(),
        };
        if let Err(err) = event.emit(&handle) {
            tracing::warn!(%err, "could not tell the UI about sidecar problems");
        }
    }))?;
    Ok(AppState::new(
        RecentList::load(recent_file),
        SettingsFile::load(config_dir.join("settings.json")),
        jobs,
        previews,
        sidecars,
        cache_dir,
    ))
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
