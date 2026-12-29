//! LAN share from the app: `album_proof::share` started and stopped for an album's latest proof,
//! with its URL and QR code for the Export page. Comments that come in reload the UI as an
//! import does. Off until the owner starts it; it stops with the project and with the app.

use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use album_core::{Error, IpcError};
use album_proof::load_book;
use album_proof::share::{self, OnImport, Running, Share};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, State};

use crate::commands::export::{album_now, project_of};
use crate::events::CommentsImportedEvent;
use crate::state::AppState;

/// Modules of light around the code, as the QR standard asks.
const QUIET: usize = 4;

/// The share running now, if any.
#[derive(Default)]
pub struct ShareSlot(Mutex<Option<Live>>);

struct Live {
    album: String,
    root: PathBuf,
    url: String,
    running: Running,
}

impl ShareSlot {
    fn take(&self) -> Option<Live> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShareView {
    pub album: String,
    pub album_name: String,
    /// The proof served: the album's latest.
    pub round: u32,
    pub url: String,
    pub qr: QrView,
}

/// A QR code as one SVG path of unit squares on a `size` × `size` grid, quiet zone included.
#[derive(Debug, Clone, Serialize, Type)]
pub struct QrView {
    pub size: u32,
    pub path: String,
}

/// Shares the latest proof of `album` on this computer's network.
#[tauri::command]
pub async fn share_start(
    app: AppHandle,
    state: State<'_, AppState>,
    slot: State<'_, ShareSlot>,
    album: String,
) -> Result<ShareView, IpcError> {
    let (root, _) = project_of(&state)?;
    let name = album_now(&state, &album)?.name;
    let proofed = load_book(&root, &album)
        .latest()
        .is_some_and(|r| Path::new(&r.folder).join("index.html").is_file());
    if !proofed {
        return Err(Error::InvalidInput("Make a client proof first.".into()).into());
    }
    let (bind, ip) = address()?;
    if let Some(old) = slot.take() {
        old.running.stop().await;
    }
    let token = share::token();
    let share = Share {
        root: root.clone(),
        album: album.clone(),
        token: token.clone(),
    };
    let running = share::start(share, bind, told(app, album.clone()))
        .await
        .map_err(|err| {
            tracing::warn!(%err, "could not share the proof");
            Error::InvalidInput("PixAlbum could not share on this network. Try again.".into())
        })?;
    let url = format!(
        "http://{}/{token}/",
        SocketAddr::new(ip, running.addr().port())
    );
    let live = Live {
        album,
        root,
        url,
        running,
    };
    let view = view(&live, name)?;
    *slot.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(live);
    Ok(view)
}

/// Stops sharing.
#[tauri::command]
pub async fn share_stop(slot: State<'_, ShareSlot>) -> Result<(), IpcError> {
    if let Some(live) = slot.take() {
        live.running.stop().await;
        tracing::info!("stopped sharing the proof");
    }
    Ok(())
}

/// What is shared now, or `null`.
#[tauri::command]
pub async fn share_state(
    state: State<'_, AppState>,
    slot: State<'_, ShareSlot>,
) -> Result<Option<ShareView>, IpcError> {
    let guard = slot.0.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(live) = guard.as_ref() else {
        return Ok(None);
    };
    let name = album_now(&state, &live.album).map_or_else(|_| live.album.clone(), |a| a.name);
    Ok(Some(view(live, name)?))
}

/// Stops the share without waiting, when the project it belongs to closes.
pub(crate) fn stop_share(app: &AppHandle) {
    if let Some(live) = app.state::<ShareSlot>().take() {
        tauri::async_runtime::spawn(live.running.stop());
        tracing::info!("stopped sharing the proof with its project");
    }
}

/// Where to listen and the address phones reach it at. Debug builds take
/// `PIXALBUM_SHARE_HOST` (e.g. 127.0.0.1), so tests never open the network.
fn address() -> Result<(SocketAddr, IpAddr), Error> {
    #[cfg(debug_assertions)]
    if let Ok(host) = std::env::var("PIXALBUM_SHARE_HOST") {
        let ip: IpAddr = host
            .parse()
            .map_err(|_| Error::InvalidInput("PIXALBUM_SHARE_HOST is not an address.".into()))?;
        return Ok(((ip, 0).into(), ip));
    }
    let ip = share::lan_ip().ok_or_else(|| {
        Error::InvalidInput(
            "This computer is not on a network. Connect it to the studio's Wi-Fi, then share again."
                .into(),
        )
    })?;
    Ok(((Ipv4Addr::UNSPECIFIED, 0).into(), ip))
}

/// Tells the UI of comments that came in, as an import by Claude Code does.
fn told(app: AppHandle, album: String) -> OnImport {
    Arc::new(move |got| {
        let event = CommentsImportedEvent {
            album: album.clone(),
            summary: got.summary(),
        };
        if let Err(err) = tauri_specta::Event::emit(&event, &app) {
            tracing::warn!(%err, "could not tell the UI about shared comments");
        }
    })
}

fn view(live: &Live, album_name: String) -> Result<ShareView, Error> {
    let round = load_book(&live.root, &live.album)
        .latest()
        .map_or(0, |r| r.n);
    Ok(ShareView {
        album: live.album.clone(),
        album_name,
        round,
        url: live.url.clone(),
        qr: qr(&live.url)?,
    })
}

pub(crate) fn qr(text: &str) -> Result<QrView, Error> {
    let code = qrcode::QrCode::new(text.as_bytes()).map_err(Error::internal)?;
    let width = code.width();
    let mut path = String::new();
    for (i, color) in code.to_colors().into_iter().enumerate() {
        if color == qrcode::Color::Dark {
            let _ = write!(path, "M{} {}h1v1h-1z", i % width + QUIET, i / width + QUIET);
        }
    }
    Ok(QrView {
        size: (width + 2 * QUIET) as u32,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_url_becomes_a_qr_path_with_its_quiet_zone() {
        let url = "http://192.168.1.20:52114/0123456789abcdef0123456789abcdef/";
        let qr = qr(url).unwrap();
        assert!(qr.size >= 21 + 8, "at least version 1 and the quiet zone");
        assert!(qr.path.starts_with('M') && qr.path.ends_with('z'));
        let first: Vec<usize> = qr.path[1..]
            .split(['h', ' '])
            .take(2)
            .map(|n| n.parse().unwrap())
            .collect();
        assert_eq!(
            first,
            vec![QUIET, QUIET],
            "the finder's corner, inside the quiet zone"
        );
    }
}
