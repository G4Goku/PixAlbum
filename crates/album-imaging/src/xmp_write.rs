//! Putting a rating and colour label into XMP sidecar text. Everything else in an existing
//! sidecar (keywords, develop settings, other apps' data) is copied through unchanged; only
//! `xmp:Rating` and `xmp:Label` are replaced.

use quick_xml::Reader;
use quick_xml::Writer;
use quick_xml::events::{BytesStart, Event};

const XMP_NS: &str = "http://ns.adobe.com/xap/1.0/";
const DESCRIPTION: &str = "rdf:Description";

#[derive(Debug, thiserror::Error)]
pub enum XmpWriteError {
    #[error("the sidecar is not readable XMP: {0}")]
    Parse(String),
    #[error("the sidecar has no rdf:Description to put the rating in")]
    NoDescription,
}

/// XMP text with `rating` (0–5, or -1 for rejected, as Bridge writes it) and `label` (red …
/// purple, or None to remove it). With `existing` sidecar text, only those two properties change;
/// without, a minimal packet is made.
pub fn with_marks(
    existing: Option<&str>,
    rating: i8,
    label: Option<&str>,
) -> Result<String, XmpWriteError> {
    let Some(text) = existing.filter(|t| !t.trim().is_empty()) else {
        return Ok(minimal(rating, label));
    };
    let (bom, body) = match text.strip_prefix('\u{feff}') {
        Some(body) => ("\u{feff}", body),
        None => ("", text),
    };
    let mut reader = Reader::from_str(body);
    let mut writer = Writer::new(Vec::new());
    let mut placed = false;
    // Inside an old `<xmp:Rating>…</xmp:Rating>` element: how deep.
    let mut skipping = 0usize;
    loop {
        let event = reader
            .read_event()
            .map_err(|e| XmpWriteError::Parse(e.to_string()))?;
        if skipping > 0 {
            match event {
                Event::Start(_) => skipping += 1,
                Event::End(_) => skipping -= 1,
                Event::Eof => return Err(XmpWriteError::Parse("it ends inside an element".into())),
                _ => {}
            }
            continue;
        }
        let written = match event {
            Event::Eof => break,
            Event::Start(e) if is_mark(e.name().as_ref()) => {
                skipping = 1;
                Ok(())
            }
            Event::Empty(e) if is_mark(e.name().as_ref()) => Ok(()),
            Event::Start(e) if e.name().as_ref() == DESCRIPTION => {
                let e = rewrite(&e, !placed, rating, label);
                placed = true;
                writer.write_event(Event::Start(e))
            }
            Event::Empty(e) if e.name().as_ref() == DESCRIPTION => {
                let e = rewrite(&e, !placed, rating, label);
                placed = true;
                writer.write_event(Event::Empty(e))
            }
            other => writer.write_event(other),
        };
        written.map_err(|e| XmpWriteError::Parse(e.to_string()))?;
    }
    if !placed {
        return Err(XmpWriteError::NoDescription);
    }
    let out =
        String::from_utf8(writer.into_inner()).map_err(|e| XmpWriteError::Parse(e.to_string()))?;
    Ok(format!("{bom}{out}"))
}

/// `xmp:Rating`, `xmp:Label`, or the same under the old `xap:` prefix.
fn is_mark(name: &str) -> bool {
    matches!(
        name,
        "xmp:Rating" | "xmp:Label" | "xap:Rating" | "xap:Label"
    )
}

/// The Description with its old marks removed; the first one also gets the new marks.
fn rewrite(
    e: &BytesStart<'_>,
    place: bool,
    rating: i8,
    label: Option<&str>,
) -> BytesStart<'static> {
    let mut out = BytesStart::new(DESCRIPTION);
    let mut has_ns = false;
    for attr in e.attributes().flatten() {
        let key = attr.key.as_ref();
        if is_mark(key) {
            continue;
        }
        has_ns |= key == "xmlns:xmp";
        out.push_attribute(attr);
    }
    if place {
        if !has_ns {
            out.push_attribute(("xmlns:xmp", XMP_NS));
        }
        out.push_attribute(("xmp:Rating", rating.to_string().as_str()));
        if let Some(label) = label {
            out.push_attribute(("xmp:Label", display_label(label).as_str()));
        }
    }
    out.into_owned()
}

/// "red" → "Red", as Lightroom and Bridge name their labels.
fn display_label(label: &str) -> String {
    let mut chars = label.chars();
    match chars.next() {
        Some(first) => first
            .to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect(),
        None => String::new(),
    }
}

fn minimal(rating: i8, label: Option<&str>) -> String {
    let label = label
        .map(|l| format!("\n    xmp:Label=\"{}\"", display_label(l)))
        .unwrap_or_default();
    format!(
        "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n \
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n  \
         <rdf:Description rdf:about=\"\"\n    xmlns:xmp=\"{XMP_NS}\"\n    \
         xmp:Rating=\"{rating}\"{label}/>\n \
         </rdf:RDF>\n</x:xmpmeta>\n"
    )
}

#[cfg(test)]
#[path = "xmp_write_tests.rs"]
mod tests;
