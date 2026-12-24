//! `view`: an album as a text outline, a few words a spread. It only reads: the album stays
//! as it is, and the app does not switch to it.

use rmcp::schemars;
use serde::Deserialize;

use crate::albums::{parse_range, pick};
use crate::host::Host;
use crate::outline::outline;

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct ViewArgs {
    /// Album id or name; default: the open or only one.
    pub album: Option<String>,
    /// Spreads, e.g. 1-8; default: all.
    pub spreads: Option<String>,
}

pub(crate) fn view(host: &dyn Host, args: ViewArgs) -> Result<String, String> {
    let albums = host.albums()?;
    let brief = pick(&albums, args.album.as_deref())?;
    let album = host.album(&brief.id)?;
    let numbers = parse_range(args.spreads.as_deref(), album.spreads.len() as u32)?;
    Ok(outline(&album, &numbers))
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
