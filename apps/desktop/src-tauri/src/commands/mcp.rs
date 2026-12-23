//! The Claude Code connection, for Settings: its state, on/off, and a new token.

use album_core::IpcError;
use tauri::{AppHandle, State};

use crate::mcp::{McpInfo, McpServer};

/// Whether Claude Code can connect, and the command that adds PixAlbum to it.
#[tauri::command]
pub async fn mcp_info(server: State<'_, McpServer>) -> Result<McpInfo, IpcError> {
    Ok(server.info().await)
}

/// Turns the connection on or off; off closes the port.
#[tauri::command]
pub async fn mcp_set_enabled(
    app: AppHandle,
    server: State<'_, McpServer>,
    enabled: bool,
) -> Result<McpInfo, IpcError> {
    Ok(server.set_enabled(&app, enabled).await?)
}

/// Makes a new token. Claude Code needs the new command.
#[tauri::command]
pub async fn mcp_new_token(
    app: AppHandle,
    server: State<'_, McpServer>,
) -> Result<McpInfo, IpcError> {
    Ok(server.new_token(&app).await?)
}
