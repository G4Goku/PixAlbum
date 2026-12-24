//! `view mode=layouts`: the layouts one spread could take, best first, as short rows Claude
//! picks from with `layout sN <id>`. Each row gives the layout's shape in the template notation
//! (`row(H, col(S, S))`, `left | right` for page pairs) and what costs it most.

use album_catalog::Catalog;
use album_doc::{Album, Element};
use album_library::{LayoutSpec, layout_shape, suggest_layouts};

/// Rows listed: enough to choose from, few enough to stay short.
const ROWS: usize = 8;

/// What the shape notation means.
const KEY: &str =
    "Key: H hero, S photo, _ space, :2 twice the share, ! bleeds, ^ bleeds outside, | the fold";

/// The listing for spread `number` (from 1).
pub(crate) fn layouts(
    album: &Album,
    catalog: &Catalog,
    number: u32,
    saved: &[LayoutSpec],
) -> Result<String, String> {
    let spread = &album.spreads[number as usize - 1];
    let photos = spread
        .elements
        .iter()
        .filter(|e| matches!(e, Element::Photo(f) if f.photo.is_some()))
        .count();
    let now = spread.template.as_deref().unwrap_or("free");
    let mut out = format!("s{number} · {photos} photos · now {now}\n");
    let found =
        suggest_layouts(catalog, album, spread.id, saved, None).map_err(|e| e.to_string())?;
    if found.is_empty() {
        out.push_str(&format!(
            "No layout to suggest: give it photos first (photos s{number} p…)."
        ));
        return Ok(out);
    }
    for s in found.iter().take(ROWS) {
        let shape = layout_shape(&s.id, saved).unwrap_or_else(|| "saved".into());
        out.push_str(&format!("{} {:.0} {shape}", s.id, s.score));
        if let Some(reason) = &s.reason {
            out.push_str(&format!(" · {reason}"));
        }
        out.push('\n');
    }
    out.push_str(KEY);
    out.push_str(&format!("\nApply: edit ops=[\"layout s{number} <id>\"]"));
    Ok(out)
}
