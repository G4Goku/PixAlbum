//! App-level commands: info for the status bar, startup handshake, log folder.

use album_core::{AppInfo, Error, IpcError};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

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
