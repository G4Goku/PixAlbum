//! App-level commands: info for the status bar, startup handshake, log folder, settings,
//! performance notes.

use album_catalog::Settings;
use album_core::{AppInfo, Error, IpcError};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::state::AppState;

/// Name, version, build profile and platform, for the status bar.
#[tauri::command]
pub fn app_info(app: AppHandle) -> AppInfo {
    let pkg = app.package_info();
    AppInfo::new(pkg.name.clone(), pkg.version.to_string())
}

/// Called by the UI after its first render: finishes the splash and shows the main window.
#[tauri::command]
pub fn app_ready(app: AppHandle) {
    crate::splash::finish(&app);
}

/// Opens the folder with the app's log files in the system file manager.
#[tauri::command]
pub fn open_log_folder(app: AppHandle) -> Result<(), IpcError> {
    let dir = app.path().app_log_dir().map_err(Error::internal)?;
    std::fs::create_dir_all(&dir).map_err(Error::from)?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(Error::internal)?;
    Ok(())
}

/// Writes a measurement the UI made (such as grid scrolling) to the log, under `perf`.
#[tauri::command]
pub fn perf_note(message: String) {
    let message: String = message.chars().take(500).collect();
    tracing::info!(target: "perf", "{message}");
}

/// Settings the Rust side needs, such as XMP write-back.
#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> Result<Settings, IpcError> {
    Ok(state.settings().get().clone())
}

/// Saves the settings. Turning XMP write-back on affects marks made from then on.
#[tauri::command]
pub async fn settings_set(state: State<'_, AppState>, settings: Settings) -> Result<(), IpcError> {
    let settings = settings.checked().map_err(Error::InvalidInput)?;
    tracing::info!(
        xmp_write_back = settings.xmp_write_back,
        studio = !settings.studio_name.is_empty(),
        "settings changed"
    );
    state.settings().set(settings).map_err(Error::from)?;
    Ok(())
}
