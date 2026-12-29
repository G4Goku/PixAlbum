//! The MCP server for Claude Code inside the app: started at launch when it is on, restarted
//! with a new token, stopped when turned off. The tools reach the app through `AppHost`, so their
//! marks and album changes share the undo history and reach the UI like the user's own.

use std::path::PathBuf;
use std::sync::Arc;

use album_catalog::MarkSet;
use album_core::{Error, IpcError};
use album_doc::{Album, NewAlbum, Preset};
use album_jobs::JobProgress;
use album_library::{LayoutSpec, SpreadColors};
use album_mcp::{
    AlbumBrief, Changed, Checked, ClientNotes, Host, Marked, McpConfig, OpenProject, ProofStarted,
    Running, Sheet, SheetOf, Started, Work,
};
use serde::Serialize;
use specta::Type;
use tauri::async_runtime::Mutex;
use tauri::{AppHandle, Manager};

use crate::commands::marks::{self, Source};
use crate::state::AppState;
use crate::{deliver, design, sheet};

/// What Settings shows about the connection to Claude Code.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct McpInfo {
    pub enabled: bool,
    /// True while the server listens.
    pub running: bool,
    pub url: String,
    /// The command that adds PixAlbum to Claude Code.
    pub command: String,
    /// Why the server is not running although it is on, or that its port changed.
    pub notice: Option<String>,
}

pub struct McpServer {
    file: PathBuf,
    inner: Mutex<Inner>,
}

struct Inner {
    config: McpConfig,
    running: Option<Running>,
    notice: Option<String>,
}

impl McpServer {
    /// Loads `mcp.json`, making a token on first use.
    pub fn new(file: PathBuf) -> Self {
        let mut config = McpConfig::load(&file);
        if config.ensure_token() {
            save(&file, &config);
        }
        Self {
            file,
            inner: Mutex::new(Inner {
                config,
                running: None,
                notice: None,
            }),
        }
    }

    /// Starts listening when the connection is on. Called once at launch.
    pub async fn start(&self, app: &AppHandle) {
        let mut inner = self.inner.lock().await;
        self.restart(app, &mut inner).await;
    }

    pub async fn info(&self) -> McpInfo {
        let inner = self.inner.lock().await;
        let port = inner
            .running
            .as_ref()
            .map_or(inner.config.port, Running::port);
        McpInfo {
            enabled: inner.config.enabled,
            running: inner.running.is_some(),
            url: album_mcp::url(port),
            command: album_mcp::connect_command(port, &inner.config.token),
            notice: inner.notice.clone(),
        }
    }

    pub async fn set_enabled(&self, app: &AppHandle, enabled: bool) -> Result<McpInfo, Error> {
        {
            let mut inner = self.inner.lock().await;
            inner.config.enabled = enabled;
            inner.config.save(&self.file)?;
            tracing::info!(enabled, "Claude Code connection turned on or off");
            self.restart(app, &mut inner).await;
        }
        Ok(self.info().await)
    }

    /// A new token: the old command stops working.
    pub async fn new_token(&self, app: &AppHandle) -> Result<McpInfo, Error> {
        {
            let mut inner = self.inner.lock().await;
            inner.config.token = album_mcp::new_token();
            inner.config.save(&self.file)?;
            tracing::info!("new token for Claude Code");
            self.restart(app, &mut inner).await;
        }
        Ok(self.info().await)
    }

    async fn restart(&self, app: &AppHandle, inner: &mut Inner) {
        if let Some(running) = inner.running.take() {
            running.stop().await;
        }
        inner.notice = None;
        if !inner.config.enabled {
            return;
        }
        let host = Arc::new(AppHost(app.clone()));
        match album_mcp::start(host, inner.config.port, inner.config.token.clone()).await {
            Ok(running) => {
                let first = inner.config.port == 0;
                if running.port() != inner.config.port {
                    if !first {
                        inner.notice = Some(format!(
                            "Port {} was taken, so PixAlbum now uses {}: run the command again.",
                            inner.config.port,
                            running.port()
                        ));
                    }
                    inner.config.port = running.port();
                    save(&self.file, &inner.config);
                }
                inner.running = Some(running);
            }
            Err(err) => {
                tracing::error!(%err, "could not start the MCP server");
                inner.notice = Some(format!("Claude Code cannot connect: {err}"));
            }
        }
    }
}

fn save(file: &std::path::Path, config: &McpConfig) {
    if let Err(err) = config.save(file) {
        tracing::error!(%err, "could not save mcp.json");
    }
}

/// The app as the MCP tools see it.
struct AppHost(AppHandle);

impl Host for AppHost {
    fn project(&self) -> Option<OpenProject> {
        let state = self.0.state::<AppState>();
        let guard = state.project();
        guard.as_ref().map(|p| OpenProject {
            name: p.name().to_string(),
            catalog: p.catalog_path(),
        })
    }

    fn jobs(&self) -> Vec<JobProgress> {
        self.0.state::<AppState>().jobs().list()
    }

    fn mark(&self, ids: &[i64], set: &MarkSet) -> Result<Marked, String> {
        let state = self.0.state::<AppState>();
        marks::run(&self.0, &state, Source::Claude, |history, project| {
            history.mark(project.catalog_mut(), ids, set)
        })
        .map(|o| Marked {
            changed: o.changed,
            message: o.message,
        })
        .map_err(|e| IpcError::from(e).message)
    }

    fn undo(&self) -> Result<Marked, String> {
        let state = self.0.state::<AppState>();
        marks::run(&self.0, &state, Source::Claude, |history, project| {
            history.undo(project.catalog_mut())
        })
        .map(|o| Marked {
            changed: o.changed,
            message: o.message,
        })
        .map_err(|e| IpcError::from(e).message)
    }

    fn albums(&self) -> Result<Vec<AlbumBrief>, String> {
        deliver::albums(&self.0.state::<AppState>()).map_err(|e| IpcError::from(e).message)
    }

    fn preflight(&self, album: &str, spreads: &[u32]) -> Result<Checked, String> {
        deliver::preflight(&self.0.state::<AppState>(), album, spreads)
            .map_err(|e| IpcError::from(e).message)
    }

    fn export(&self, album: &str, spreads: &[u32], dest: Option<&str>) -> Result<Started, String> {
        let started = deliver::export(&self.0, &self.0.state::<AppState>(), album, spreads, dest)
            .map_err(|e| IpcError::from(e).message)?;
        tracing::info!(album, job = started.job, "export started by Claude");
        Ok(started)
    }

    fn proof(&self, album: &str) -> Result<ProofStarted, String> {
        let started =
            crate::commands::client_proof::start_proof(&self.0, &self.0.state::<AppState>(), album)
                .map_err(|e| IpcError::from(e).message)?;
        tracing::info!(album, job = started.job, "proof started by Claude");
        Ok(ProofStarted {
            job: started.job,
            round: started.round,
            folder: started.folder,
        })
    }

    fn import_comments(&self, album: &str, path: &str) -> Result<String, String> {
        let state = self.0.state::<AppState>();
        let got = crate::commands::client_comments::import_file(&state, album, path.as_ref())
            .map_err(|e| IpcError::from(e).message)?;
        let summary = got.summary();
        let event = crate::events::CommentsImportedEvent {
            album: album.to_owned(),
            summary: summary.clone(),
        };
        if let Err(err) = tauri_specta::Event::emit(&event, &self.0) {
            tracing::warn!(%err, "could not tell the UI about imported comments");
        }
        Ok(summary)
    }

    fn client(&self, album: &str) -> ClientNotes {
        crate::commands::client_status::client_notes(&self.0.state::<AppState>(), album)
            .unwrap_or_default()
    }

    fn album(&self, id: &str) -> Result<Album, String> {
        design::album(&self.0.state::<AppState>(), id)
    }

    fn presets(&self) -> Vec<Preset> {
        design::presets(&self.0.state::<AppState>())
    }

    fn saved_layouts(&self) -> Vec<LayoutSpec> {
        self.0.state::<AppState>().layouts().list()
    }

    fn looks(&self) -> album_doc::Looks {
        crate::commands::looks::looks_of(&self.0.state::<AppState>())
    }

    fn fonts(&self) -> album_doc::CustomFonts {
        crate::commands::fonts::fonts_of(&self.0.state::<AppState>())
    }

    fn colors(&self) -> Arc<SpreadColors> {
        self.0.state::<AppState>().colors().clone()
    }

    fn create(&self, spec: NewAlbum) -> Result<String, String> {
        design::create(&self.0, &self.0.state::<AppState>(), spec)
    }

    fn change(&self, id: &str, work: &mut Work<'_>) -> Result<Changed, String> {
        design::change(&self.0, &self.0.state::<AppState>(), id, work)
    }

    fn undo_album(&self, id: &str, redo: bool) -> Result<Changed, String> {
        design::undo(&self.0, &self.0.state::<AppState>(), id, redo)
    }

    fn sheet(&self, of: &SheetOf, width: u32) -> Result<Sheet, String> {
        sheet::sheet(&self.0, of, width)
    }
}
