//! LAN share: an album's latest proof served on the studio's network, at a URL with a random
//! token, for phones and tablets in the studio. The page is the proof on disk in share mode, its
//! images only the files that page names, and the one thing it takes is the client's comments,
//! imported as a comments file is. Every other path, and any wrong token, is a plain 404.

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::ProofError;
use crate::feedback::{self, Imported, MAX_FILE};
use crate::flipbook::{read_data, share_page};
use crate::round::{load_book, save_book};

/// Told of each comments file that came in and was kept.
pub type OnImport = Arc<dyn Fn(&Imported) + Send + Sync>;

/// What is shared: the latest proof of `album` in the project at `root`.
#[derive(Debug, Clone)]
pub struct Share {
    pub root: PathBuf,
    pub album: String,
    pub token: String,
}

struct Ctx {
    share: Share,
    on_import: OnImport,
    /// One import at a time, so two phones sending at once do not lose one of them.
    book: Mutex<()>,
}

/// A listening share. Dropping it leaves the server running; call [`Running::stop`].
pub struct Running {
    addr: SocketAddr,
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

impl Running {
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Stops listening; requests in progress finish first.
    pub async fn stop(self) {
        let _ = self.stop.send(());
        let _ = self.task.await;
    }
}

/// Listens on `bind` (port 0: a free one). Must run inside a Tokio runtime.
pub async fn start(share: Share, bind: SocketAddr, on_import: OnImport) -> io::Result<Running> {
    if share.token.len() < 32 {
        return Err(io::Error::other("the share token is too short"));
    }
    let listener = TcpListener::bind(bind).await?;
    let addr = listener.local_addr()?;
    let (stop, stopped) = oneshot::channel::<()>();
    let app = router(share, on_import);
    let task = tokio::spawn(async move {
        let serve = axum::serve(listener, app).with_graceful_shutdown(async move {
            let _ = stopped.await;
        });
        if let Err(err) = serve.await {
            tracing::error!(%err, "the proof share stopped");
        }
    });
    tracing::info!(port = addr.port(), "sharing a proof on the network");
    Ok(Running { addr, stop, task })
}

/// A new token: 128 random bits as hex.
pub fn token() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the operating system's random source is unavailable");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// This computer's address on its network: the one the default route leaves from. Connecting a
/// UDP socket sends nothing; the address is a documentation one, never reached. `None` when the
/// computer is on no network.
pub fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

pub(crate) fn router(share: Share, on_import: OnImport) -> Router {
    let ctx = Arc::new(Ctx {
        share,
        on_import,
        book: Mutex::new(()),
    });
    Router::new()
        .route("/{token}", get(to_page))
        .route("/{token}/", get(page))
        .route("/{token}/spreads/{file}", get(image))
        .route("/{token}/comments", axum::routing::post(comments))
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(MAX_FILE))
        .layer(middleware::map_response(private))
        .with_state(ctx)
}

async fn to_page(State(ctx): State<Arc<Ctx>>, Path(token): Path<String>) -> Response {
    if !ctx.is(&token) {
        return not_found().await;
    }
    Redirect::temporary(&format!("/{token}/")).into_response()
}

async fn page(State(ctx): State<Arc<Ctx>>, Path(token): Path<String>) -> Response {
    if !ctx.is(&token) {
        return not_found().await;
    }
    match ctx.proof().and_then(|(_, html)| share_page(&html)) {
        Some(html) => ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], html).into_response(),
        None => gone(),
    }
}

async fn image(
    State(ctx): State<Arc<Ctx>>,
    Path((token, file)): Path<(String, String)>,
) -> Response {
    if !ctx.is(&token) {
        return not_found().await;
    }
    let Some((folder, html)) = ctx.proof() else {
        return gone();
    };
    // Only a file the page itself names, by the name it gives; nothing from the request is a path.
    let wanted = format!("spreads/{file}");
    let named = read_data(&html).and_then(|data| {
        data.pages
            .into_iter()
            .map(|p| p.file)
            .find(|f| *f == wanted && safe(f))
    });
    let Some(named) = named else {
        return not_found().await;
    };
    match std::fs::read(folder.join(named)) {
        Ok(bytes) => ([(header::CONTENT_TYPE, "image/jpeg")], bytes).into_response(),
        Err(_) => gone(),
    }
}

async fn comments(State(ctx): State<Arc<Ctx>>, Path(token): Path<String>, body: Bytes) -> Response {
    if !ctx.is(&token) {
        return not_found().await;
    }
    let share = &ctx.share;
    let got = {
        let _one = ctx.book.lock().unwrap_or_else(PoisonError::into_inner);
        let mut book = load_book(&share.root, &share.album);
        let got = feedback::import(&mut book, &share.album, &body, album_doc::now_ms());
        match got {
            Ok(got) => match save_book(&share.root, &share.album, &book) {
                Ok(()) => got,
                Err(err) => {
                    tracing::error!(%err, "could not keep shared comments");
                    return text(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "The studio's computer could not keep these comments. Try again.",
                    );
                }
            },
            Err(ProofError::Comments(why)) => return text(StatusCode::BAD_REQUEST, &why),
            Err(err) => return text(StatusCode::INTERNAL_SERVER_ERROR, &err.to_string()),
        }
    };
    tracing::info!(album = %share.album, round = got.round, comments = got.comments, "client comments received");
    (ctx.on_import)(&got);
    let reply = serde_json::json!({ "summary": got.summary() }).to_string();
    ([(header::CONTENT_TYPE, "application/json")], reply).into_response()
}

async fn not_found() -> Response {
    text(StatusCode::NOT_FOUND, "Not found.")
}

fn gone() -> Response {
    text(
        StatusCode::NOT_FOUND,
        "This proof is no longer on the studio's computer.",
    )
}

fn text(status: StatusCode, words: &str) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        words.to_owned(),
    )
        .into_response()
}

/// Nothing kept by the browser or shown to another site: the token is in the URL.
async fn private(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// A page's image name: `spreads/` and a plain file name.
fn safe(file: &str) -> bool {
    file.strip_prefix("spreads/").is_some_and(|name| {
        !name.is_empty() && !name.contains(['/', '\\', ':']) && !name.starts_with('.')
    })
}

impl Ctx {
    fn is(&self, token: &str) -> bool {
        let (a, b) = (token.as_bytes(), self.share.token.as_bytes());
        a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
    }

    /// The latest proof's folder and page, as made.
    fn proof(&self) -> Option<(PathBuf, String)> {
        let book = load_book(&self.share.root, &self.share.album);
        let folder = PathBuf::from(&book.latest()?.folder);
        let html = std::fs::read_to_string(folder.join("index.html")).ok()?;
        Some((folder, html))
    }
}

#[cfg(test)]
#[path = "share_tests.rs"]
mod tests;
