//! PixAlbum desktop shell: a thin Tauri layer over the `album-*` crates.

mod commands;
mod deliver;
mod design;
mod events;
mod mcp;
mod protocol;
mod sheet;
mod splash;
mod state;

use std::sync::Arc;

use album_catalog::{RecentList, SettingsFile};
use album_doc::{FONTS_DIR, Saver, UserPresets};
use album_jobs::{Jobs, Pool, default_threads};
use album_library::{Analysis, Previews, SavedLayouts, SidecarWriter};
use commands::{
    album_versions, albums, app as app_cmd, build, cameras, carousel, client_comments,
    client_proof, contact_sheet, export, files, fonts, jobs, layouts, library, looks, marks,
    mcp as mcp_cmd, photos, project, proof, proof_compare, reflow, sample, share,
};
use events::{
    AlbumChangedEvent, AlbumSavedEvent, AnalysisChangedEvent, CommentsImportedEvent,
    FilesCheckedEvent, JobProgressEvent, LibraryChangedEvent, MarksChangedEvent,
    PreviewsReadyEvent, SidecarProblemEvent,
};
use mcp::McpServer;
use state::{AlbumServices, AppState, PhotoServices};
use tauri::{AppHandle, Manager, RunEvent};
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
            sample::sample_project_open,
            sample::sample_album_build,
            jobs::jobs_list,
            jobs::job_cancel,
            library::import_start,
            library::thumbs_prioritize,
            photos::photos_list,
            photos::photos_count,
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
            albums::albums_list,
            albums::album_create,
            albums::album_open,
            albums::album_current,
            albums::album_close,
            albums::album_edit,
            albums::album_add_cover,
            albums::album_undo,
            albums::album_redo,
            albums::album_delete,
            reflow::album_reflow,
            looks::looks_list,
            looks::look_import,
            looks::look_remove,
            fonts::fonts_list,
            fonts::fonts_add,
            fonts::font_remove,
            album_versions::album_versions,
            album_versions::album_version_save,
            album_versions::album_version_restore,
            album_versions::presets_list,
            album_versions::preset_save,
            album_versions::preset_delete,
            album_versions::album_catalog,
            layouts::layout_suggest,
            layouts::layout_designs,
            layouts::layout_apply,
            layouts::layout_save,
            layouts::layout_remove,
            build::build_blueprints,
            build::album_build_preview,
            build::album_build,
            export::export_setup,
            export::export_settings_save,
            export::export_preflight,
            export::export_start,
            export::export_open_folder,
            proof::spread_proof,
            client_proof::proof_rounds,
            client_proof::proof_make,
            client_proof::proof_open_folder,
            client_comments::proof_comments,
            client_comments::proof_comments_import,
            client_comments::proof_comment_done,
            proof_compare::proof_compare,
            carousel::carousel_make,
            carousel::carousel_show,
            contact_sheet::contact_sheet_spreads,
            contact_sheet::contact_sheet_photos,
            contact_sheet::contact_sheet_show,
            share::share_start,
            share::share_stop,
            share::share_state,
        ])
        .events(collect_events![
            JobProgressEvent,
            LibraryChangedEvent,
            FilesCheckedEvent,
            PreviewsReadyEvent,
            AnalysisChangedEvent,
            MarksChangedEvent,
            SidecarProblemEvent,
            AlbumSavedEvent,
            AlbumChangedEvent,
            CommentsImportedEvent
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
            let version = app.package_info().version.to_string();
            album_core::crash::install_panic_hook(&log_dir, &version);
            tracing::info!(version = %version, "PixAlbum starting");
            app.manage(app_state(app.handle())?);
            app.manage(commands::proof::ProofSlot::default());
            app.manage(commands::proof_compare::CompareSlot::default());
            app.manage(commands::carousel::CarouselSlot::default());
            app.manage(commands::contact_sheet::ContactSlot::default());
            app.manage(commands::share::ShareSlot::default());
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
        .build(tauri::generate_context!())
        .expect("error while building PixAlbum")
        .run(|app, event| {
            if let RunEvent::Exit = event
                && let Some(state) = app.try_state::<AppState>()
            {
                // The last album change reaches the disk before the process ends.
                albums::close_album(&state);
            }
        });
}

/// Recent projects, settings, background jobs (reported to the UI), preview making and photo
/// checks on a shared pool, the XMP sidecar writer, the album saver and the user's print sizes.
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
    let pool = Arc::new(Pool::new(default_threads()));
    let handle = app.clone();
    let on_change = Arc::new(move |project: &str, analysed: u32| {
        let event = AnalysisChangedEvent {
            project: project.to_owned(),
            analysed,
        };
        if let Err(err) = event.emit(&handle) {
            tracing::warn!(%err, "could not tell the UI about photo checks");
        }
    });
    let analysis = Analysis::new(pool.clone(), jobs.clone(), cache_dir.clone(), on_change);
    let handle = app.clone();
    let checks = analysis.clone();
    let on_ready = Arc::new(move |project: &str, ids: &[i64]| {
        // Photos are checked from their previews, once these are made.
        checks.ensure();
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
    let handle = app.clone();
    let own_fonts = config_dir.join(FONTS_DIR);
    let saver = Saver::start(
        Arc::new(
            move |id: &str, revision: u32, result: &album_doc::Result<()>| {
                if result.is_ok()
                    && let Some(state) = handle.try_state::<AppState>()
                    && let Some(open) = state.album().as_mut()
                    && open.session.album().id == id
                {
                    open.session.mark_saved(revision);
                }
                let event = AlbumSavedEvent {
                    id: id.to_owned(),
                    revision,
                    problem: result.as_ref().err().map(ToString::to_string),
                };
                if let Err(err) = event.emit(&handle) {
                    tracing::warn!(%err, "could not tell the UI an album was saved");
                }
            },
        ),
        Some(own_fonts.clone()),
    )?;
    Ok(AppState::new(
        RecentList::load(recent_file),
        SettingsFile::load(config_dir.join("settings.json")),
        jobs,
        PhotoServices { previews, analysis },
        sidecars,
        AlbumServices {
            fonts_dir: own_fonts,
            saver,
            presets: UserPresets::new(config_dir.join("presets.json")),
            layouts: SavedLayouts::new(config_dir.join("layouts.json")),
        },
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
