//! PDF/X-4 files from an export's page parts: each page one JPEG at its full size, with trim
//! and bleed boxes, the output intent and the metadata PDF/X asks for (ISO 15930-7).
//!
//! The file is streamed to disk object by object, so an album of large spreads is never held in
//! memory: each object is its own `pdf_writer::Chunk`, and the cross-reference table is
//! written here from the offsets.
//!
//! Pages are drawn in DeviceRGB, which PDF/X reads as the output intent's colours: the pixels
//! already are in the export profile, so a RIP prints them without converting.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use pdf_writer::types::{OutputIntentSubtype, TrappingStatus};
use pdf_writer::writers::{Catalog, DocumentInfo};
use pdf_writer::{Chunk, Content, Date, Filter, Name, Rect, Ref, Str, TextStr};

use crate::Error;
use crate::manifest::{FileEntry, checksum};
use crate::report::{Utc, utc};

/// Points per millimetre.
const PT_PER_MM: f64 = 72.0 / 25.4;

/// Where a page has bleed: all round, or (a page cut at the fold) all but the fold's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bleed {
    All,
    /// The left page of a spread: no bleed on its right.
    LeftPage,
    /// The right page: no bleed on its left.
    RightPage,
}

/// One page: a JPEG part of the export.
#[derive(Debug, Clone)]
pub struct PdfPage {
    pub jpeg: PathBuf,
    pub width: u32,
    pub height: u32,
    pub bleed: Bleed,
}

/// What the whole file says about itself.
#[derive(Debug, Clone)]
pub struct PdfMeta<'a> {
    pub title: &'a str,
    /// "PixAlbum 0.10.0".
    pub app: &'a str,
    pub dpi: u32,
    pub bleed_mm: f64,
    /// The output intent's profile (an output-device profile, see `printer::printer_icc`).
    pub intent_icc: &'a [u8],
    /// The profile's description: the output condition.
    pub condition: &'a str,
    /// Milliseconds since 1970 (UTC).
    pub at_ms: f64,
    /// Stays the same while the pages do: the file's ID.
    pub id: [u8; 16],
}

/// A page's boxes in points: (media = bleed box, trim box).
pub fn page_boxes(page: &PdfPage, dpi: u32, bleed_mm: f64) -> (Rect, Rect) {
    let pt = |px: u32| (f64::from(px) * 72.0 / f64::from(dpi)) as f32;
    let (w, h) = (pt(page.width), pt(page.height));
    let b = (bleed_mm * PT_PER_MM) as f32;
    let (left, right) = match page.bleed {
        Bleed::All => (b, b),
        Bleed::LeftPage => (b, 0.0),
        Bleed::RightPage => (0.0, b),
    };
    (
        Rect::new(0.0, 0.0, w, h),
        Rect::new(left, b, w - right, h - b),
    )
}

/// Writes the PDF at `path` (through a part file, renamed when done). `cancelled` is asked
/// between pages.
pub fn assemble(
    path: &Path,
    pages: &[PdfPage],
    meta: &PdfMeta,
    cancelled: &dyn Fn() -> bool,
) -> Result<FileEntry, Error> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let part = path.with_file_name(format!(".{name}.part"));
    let fail = |e: std::io::Error| Error::Write(format!("{name}: {e}"));
    let written = (|| {
        let file = File::create(&part).map_err(fail)?;
        let mut out = Out {
            w: BufWriter::with_capacity(1 << 20, file),
            at: 0,
            offsets: Vec::new(),
        };
        write_file(&mut out, pages, meta, cancelled).map_err(|e| match e {
            Failed::Io(e) => fail(e),
            Failed::Cancelled => Error::Cancelled,
            Failed::Other(e) => e,
        })?;
        out.w.flush().map_err(fail)?;
        drop(out);
        std::fs::rename(&part, path).map_err(fail)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    let bytes = std::fs::metadata(path).map_err(fail)?.len();
    Ok(FileEntry {
        name,
        width: pages.iter().map(|p| p.width).max().unwrap_or(0),
        height: pages.iter().map(|p| p.height).max().unwrap_or(0),
        bytes,
        blake3: checksum(path)?,
        pages: Some(pages.len() as u32),
    })
}

enum Failed {
    Io(std::io::Error),
    Cancelled,
    Other(Error),
}

impl From<std::io::Error> for Failed {
    fn from(e: std::io::Error) -> Self {
        Failed::Io(e)
    }
}

/// The file being written: where it is, and where each object starts.
struct Out {
    w: BufWriter<File>,
    at: u64,
    offsets: Vec<(i32, u64)>,
}

impl Out {
    fn raw(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.w.write_all(bytes)?;
        self.at += bytes.len() as u64;
        Ok(())
    }

    /// One object, written by `f` into a chunk of its own.
    fn object(&mut self, id: Ref, f: impl FnOnce(&mut Chunk)) -> std::io::Result<()> {
        let mut chunk = Chunk::new();
        f(&mut chunk);
        self.offsets.push((id.get(), self.at));
        self.raw(chunk.as_bytes())
    }
}

const CATALOG: Ref = Ref::new(1);
const PAGES: Ref = Ref::new(2);
const INFO: Ref = Ref::new(3);
const METADATA: Ref = Ref::new(4);
const PROFILE: Ref = Ref::new(5);

/// Page `n`'s objects: the page, its content and its image.
fn page_refs(n: usize) -> (Ref, Ref, Ref) {
    let first = 6 + 3 * n as i32;
    (Ref::new(first), Ref::new(first + 1), Ref::new(first + 2))
}

fn write_file(
    out: &mut Out,
    pages: &[PdfPage],
    meta: &PdfMeta,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Failed> {
    // PDF/X-4 is based on PDF 1.6; the second line marks the file as binary.
    out.raw(b"%PDF-1.6\n%\xe2\xe3\xcf\xd3\n\n")?;
    let when = utc(meta.at_ms);
    let date = pdf_date(when);
    let id_hex = hex(&meta.id);
    out.object(CATALOG, |c| {
        let mut cat = c.indirect(CATALOG).start::<Catalog>();
        cat.pages(PAGES).metadata(METADATA);
        let mut intents = cat.output_intents();
        intents
            .push()
            .subtype(OutputIntentSubtype::PDFX)
            .output_condition_identifier(TextStr(meta.condition))
            .output_condition(TextStr(meta.condition))
            .info(TextStr(meta.condition))
            .dest_output_profile(PROFILE);
    })?;
    out.object(PAGES, |c| {
        c.pages(PAGES)
            .kids((0..pages.len()).map(|n| page_refs(n).0))
            .count(pages.len() as i32);
    })?;
    out.object(INFO, |c| {
        let mut info = c.indirect(INFO).start::<DocumentInfo>();
        info.title(TextStr(meta.title))
            .creator(TextStr(meta.app))
            .producer(TextStr(meta.app))
            .creation_date(date)
            .modified_date(date)
            .trapped(TrappingStatus::NotTrapped);
        info.pair(Name(b"GTS_PDFXVersion"), Str(b"PDF/X-4"));
    })?;
    let xmp = xmp(meta, when, &id_hex);
    out.object(METADATA, |c| {
        c.metadata(METADATA, xmp.as_bytes());
    })?;
    out.object(PROFILE, |c| {
        c.icc_profile(PROFILE, meta.intent_icc).n(3);
    })?;
    for (n, page) in pages.iter().enumerate() {
        if cancelled() {
            return Err(Failed::Cancelled);
        }
        let (page_ref, content_ref, image_ref) = page_refs(n);
        let (media, trim) = page_boxes(page, meta.dpi, meta.bleed_mm);
        out.object(page_ref, |c| {
            let mut p = c.page(page_ref);
            p.parent(PAGES)
                .media_box(media)
                .bleed_box(media)
                .trim_box(trim)
                .contents(content_ref);
            p.resources().x_objects().pair(Name(b"Im0"), image_ref);
        })?;
        let mut content = Content::new();
        content
            .save_state()
            .transform([media.x2, 0.0, 0.0, media.y2, 0.0, 0.0])
            .x_object(Name(b"Im0"))
            .restore_state();
        let content = content.finish();
        out.object(content_ref, |c| {
            c.stream(content_ref, &content);
        })?;
        let jpeg = std::fs::read(&page.jpeg)?;
        let (w, h) = (
            i32::try_from(page.width).map_err(|_| too_big())?,
            i32::try_from(page.height).map_err(|_| too_big())?,
        );
        out.object(image_ref, |c| {
            let mut image = c.image_xobject(image_ref, &jpeg);
            image.filter(Filter::DctDecode);
            image.width(w).height(h);
            image.color_space().device_rgb();
            image.bits_per_component(8);
        })?;
    }
    write_xref(out, &id_hex)?;
    Ok(())
}

fn too_big() -> Failed {
    Failed::Other(Error::Encode("the page is too large for a PDF".into()))
}

/// The cross-reference table and the trailer.
fn write_xref(out: &mut Out, id_hex: &str) -> std::io::Result<()> {
    let mut offsets = std::mem::take(&mut out.offsets);
    offsets.sort_unstable();
    let size = offsets.last().map_or(1, |&(id, _)| id + 1);
    let start = out.at;
    let mut table = format!("xref\n0 {size}\n0000000000 65535 f\r\n");
    let mut next = 1;
    for (id, at) in offsets {
        // Unused numbers (none are left today) would be free entries.
        while next < id {
            table.push_str("0000000000 65535 f\r\n");
            next += 1;
        }
        table.push_str(&format!("{at:010} 00000 n\r\n"));
        next += 1;
    }
    table.push_str(&format!(
        "trailer\n<< /Size {size} /Root {} 0 R /Info {} 0 R /ID [<{id_hex}> <{id_hex}>] >>\n\
         startxref\n{start}\n%%EOF\n",
        CATALOG.get(),
        INFO.get()
    ));
    out.raw(table.as_bytes())
}

fn pdf_date(t: Utc) -> Date {
    let n = |v: i64| v.clamp(0, 99) as u8;
    Date::new(t.year.clamp(0, 9999) as u16)
        .month(n(t.month))
        .day(n(t.day))
        .hour(n(t.hour))
        .minute(n(t.minute))
        .second(n(t.second))
        .utc_offset_hour(0)
        .utc_offset_minute(0)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// The XMP packet: the same facts as the Info dictionary, and the PDF/X version.
fn xmp(meta: &PdfMeta, t: Utc, id_hex: &str) -> String {
    let when = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        t.year, t.month, t.day, t.hour, t.minute, t.second
    );
    let uuid = |hex: &str| {
        let h = hex.to_ascii_lowercase();
        format!(
            "uuid:{}-{}-{}-{}-{}",
            &h[0..8],
            &h[8..12],
            &h[12..16],
            &h[16..20],
            &h[20..32]
        )
    };
    let (title, app) = (escape(meta.title), escape(meta.app));
    let doc = uuid(id_hex);
    format!(
        r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:dc="http://purl.org/dc/elements/1.1/"
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:pdf="http://ns.adobe.com/pdf/1.3/"
    xmlns:xmpMM="http://ns.adobe.com/xap/1.0/mm/"
    xmlns:pdfxid="http://www.npes.org/pdfx/ns/id/">
   <dc:format>application/pdf</dc:format>
   <dc:title><rdf:Alt><rdf:li xml:lang="x-default">{title}</rdf:li></rdf:Alt></dc:title>
   <xmp:CreatorTool>{app}</xmp:CreatorTool>
   <xmp:CreateDate>{when}</xmp:CreateDate>
   <xmp:ModifyDate>{when}</xmp:ModifyDate>
   <xmp:MetadataDate>{when}</xmp:MetadataDate>
   <pdf:Producer>{app}</pdf:Producer>
   <pdf:Trapped>False</pdf:Trapped>
   <xmpMM:DocumentID>{doc}</xmpMM:DocumentID>
   <xmpMM:InstanceID>{doc}</xmpMM:InstanceID>
   <xmpMM:VersionID>1</xmpMM:VersionID>
   <xmpMM:RenditionClass>default</xmpMM:RenditionClass>
   <pdfxid:GTS_PDFXVersion>PDF/X-4</pdfxid:GTS_PDFXVersion>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
#[path = "pdf_tests.rs"]
mod tests;
