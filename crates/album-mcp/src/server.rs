//! The HTTP side: 127.0.0.1 only, a bearer token on every request, browser origins refused, and
//! MCP Streamable HTTP at `/mcp`. Stateless: each call stands alone, so restarting the app does
//! not break Claude Code's connection.

use std::io;
use std::net::Ipv4Addr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::host::Host;
use crate::tools::Tools;

/// A listening server. Dropping it leaves the server running; call [`Running::stop`].
pub struct Running {
    port: u16,
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

impl Running {
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Stops listening; calls in progress finish first.
    pub async fn stop(self) {
        let _ = self.stop.send(());
        let _ = self.task.await;
    }
}

/// Listens on 127.0.0.1:`port`, or on a free port when `port` is 0 or taken: see
/// [`Running::port`]. Must run inside a Tokio runtime.
pub async fn start(host: Arc<dyn Host>, port: u16, token: String) -> io::Result<Running> {
    if token.len() < 32 {
        return Err(io::Error::other("the MCP token is too short"));
    }
    let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await {
        Ok(listener) => listener,
        Err(err) if port != 0 => {
            tracing::warn!(port, %err, "the MCP port is taken; choosing another");
            TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?
        }
        Err(err) => return Err(err),
    };
    let port = listener.local_addr()?.port();
    let (stop, stopped) = oneshot::channel::<()>();
    let app = router(host, token);
    let task = tokio::spawn(async move {
        let serve = axum::serve(listener, app).with_graceful_shutdown(async move {
            let _ = stopped.await;
        });
        if let Err(err) = serve.await {
            tracing::error!(%err, "the MCP server stopped");
        }
    });
    tracing::info!(port, "MCP server listening on 127.0.0.1");
    Ok(Running { port, stop, task })
}

pub(crate) fn router(host: Arc<dyn Host>, token: String) -> Router {
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_sse_keep_alive(None)
        // Only loopback Host headers (the default) and no browser pages.
        .enforce_origin_validation();
    let service = StreamableHttpService::new(
        move || Ok(Tools::new(Arc::clone(&host))),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    Router::new()
        .route_service("/mcp", service)
        .layer(middleware::from_fn_with_state(
            Arc::<str>::from(token),
            check_token,
        ))
}

async fn check_token(State(token): State<Arc<str>>, request: Request, next: Next) -> Response {
    let given = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    if !same(given.trim().as_bytes(), token.as_bytes()) {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            "PixAlbum: wrong or missing token. Copy the command again from PixAlbum Settings.",
        )
            .into_response();
    }
    next.run(request).await
}

/// Compares in constant time, so how long a refusal takes does not give the token away.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;
