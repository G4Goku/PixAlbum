//! A check of our PDFs against what PDF/X-4 (ISO 15930-7) asks of them, read back with lopdf, an
//! independent reader: the header, a cross-reference table whose offsets each start their
//! object, the trailer's ID and no encryption, the output intent with an output-device
//! profile, XMP saying PDF/X-4, Info with Trapped, and every page's boxes nested
//! (TrimBox ⊆ BleedBox ⊆ MediaBox) around one JPEG drawn over the whole page.
#![allow(dead_code)]

use lopdf::{Dictionary, Document, Object};

/// One page as read back.
pub struct Page {
    pub media: [f32; 4],
    pub bleed: [f32; 4],
    pub trim: [f32; 4],
    pub width: i64,
    pub height: i64,
    pub jpeg: Vec<u8>,
}

/// Checks `bytes` and returns its pages. Panics with what is wrong.
pub fn check_pdfx(bytes: &[u8]) -> Vec<Page> {
    assert!(bytes.starts_with(b"%PDF-1.6\n"), "header");
    assert!(bytes.ends_with(b"%%EOF\n"), "end");
    check_xref(bytes);
    let doc = Document::load_mem(bytes).expect("lopdf reads the file");
    let trailer = &doc.trailer;
    assert!(!trailer.has(b"Encrypt"), "no encryption");
    let id = trailer.get(b"ID").and_then(Object::as_array).expect("ID");
    assert_eq!(id.len(), 2, "ID pair");
    for part in id {
        assert_eq!(part.as_str().expect("ID string").len(), 16, "ID bytes");
    }

    let info = deref_dict(&doc, trailer.get(b"Info").unwrap());
    for key in [
        &b"Title"[..],
        b"Producer",
        b"Creator",
        b"CreationDate",
        b"ModDate",
    ] {
        assert!(info.has(key), "Info {}", String::from_utf8_lossy(key));
    }
    assert_eq!(name(info.get(b"Trapped").unwrap()), b"False", "Trapped");
    assert_eq!(
        info.get(b"GTS_PDFXVersion").unwrap().as_str().unwrap(),
        b"PDF/X-4"
    );

    let catalog = doc.catalog().expect("catalog");
    let metadata = deref_stream(&doc, catalog.get(b"Metadata").expect("Metadata"));
    assert_eq!(name(metadata.dict.get(b"Subtype").unwrap()), b"XML");
    assert!(!metadata.dict.has(b"Filter"), "XMP is not compressed");
    let xmp = String::from_utf8(metadata.content.clone()).expect("XMP is UTF-8");
    for want in [
        "<pdfxid:GTS_PDFXVersion>PDF/X-4</pdfxid:GTS_PDFXVersion>",
        "<pdf:Trapped>False</pdf:Trapped>",
        "<xmpMM:DocumentID>uuid:",
        "<xmpMM:VersionID>1</xmpMM:VersionID>",
        "<xmpMM:RenditionClass>default</xmpMM:RenditionClass>",
        "<xmp:CreateDate>",
        "<xmp:ModifyDate>",
        "<xmp:MetadataDate>",
    ] {
        assert!(xmp.contains(want), "XMP {want}");
    }

    let intents = catalog
        .get(b"OutputIntents")
        .and_then(Object::as_array)
        .expect("OutputIntents");
    let pdfx: Vec<&Dictionary> = intents
        .iter()
        .map(|o| o.as_dict().expect("an intent"))
        .filter(|d| name(d.get(b"S").unwrap()) == b"GTS_PDFX")
        .collect();
    assert_eq!(pdfx.len(), 1, "one GTS_PDFX intent");
    let intent = pdfx[0];
    assert!(intent.has(b"OutputConditionIdentifier"));
    let profile = deref_stream(&doc, intent.get(b"DestOutputProfile").unwrap());
    assert_eq!(profile.dict.get(b"N").unwrap().as_i64().unwrap(), 3, "RGB");
    let icc = &profile.content;
    assert_eq!(&icc[12..16], b"prtr", "an output-device profile");
    assert_eq!(&icc[16..20], b"RGB ", "an RGB profile");
    assert_eq!(&icc[36..40], b"acsp", "an ICC profile");
    assert_eq!(
        u32::from_be_bytes(icc[0..4].try_into().unwrap()) as usize,
        icc.len(),
        "the profile's own length"
    );

    let mut out = Vec::new();
    for (_, page_id) in doc.get_pages() {
        let page = doc.get_dictionary(page_id).unwrap();
        let media = rect(page.get(b"MediaBox").expect("MediaBox"));
        let bleed = rect(page.get(b"BleedBox").expect("BleedBox"));
        let trim = rect(page.get(b"TrimBox").expect("TrimBox"));
        assert!(inside(&bleed, &media), "BleedBox inside MediaBox");
        assert!(inside(&trim, &bleed), "TrimBox inside BleedBox");
        assert!(
            trim[2] > trim[0] && trim[3] > trim[1],
            "a trim box with area"
        );
        let resources = deref_dict(&doc, page.get(b"Resources").unwrap());
        let xobjects = deref_dict(&doc, resources.get(b"XObject").unwrap());
        assert_eq!(xobjects.len(), 1, "one image a page");
        let (_, image) = xobjects.iter().next().unwrap();
        let image = deref_stream(&doc, image);
        let d = &image.dict;
        assert_eq!(name(d.get(b"Subtype").unwrap()), b"Image");
        assert_eq!(name(d.get(b"Filter").unwrap()), b"DCTDecode");
        assert_eq!(name(d.get(b"ColorSpace").unwrap()), b"DeviceRGB");
        assert_eq!(d.get(b"BitsPerComponent").unwrap().as_i64().unwrap(), 8);
        let content = deref_stream(&doc, page.get(b"Contents").unwrap());
        let ops = String::from_utf8(content.content.clone()).unwrap();
        assert!(ops.contains("/Im0 Do"), "the page draws its image");
        assert!(ops.contains(" 0 0 cm"), "the image is scaled to the page");
        out.push(Page {
            media,
            bleed,
            trim,
            width: d.get(b"Width").unwrap().as_i64().unwrap(),
            height: d.get(b"Height").unwrap().as_i64().unwrap(),
            jpeg: image.content.clone(),
        });
    }
    assert!(!out.is_empty(), "pages");
    out
}

/// Every in-use entry of the table points at "N 0 obj" for its own N.
fn check_xref(bytes: &[u8]) {
    let text = String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(64)..]).into_owned();
    let start: usize = text
        .split("startxref")
        .nth(1)
        .and_then(|t| t.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .expect("startxref");
    assert!(
        bytes[start..].starts_with(b"xref\n0 "),
        "startxref points at xref"
    );
    let head_end = start + bytes[start..].iter().position(|&b| b == b'\n').unwrap() + 1;
    let count_end = head_end + bytes[head_end..].iter().position(|&b| b == b'\n').unwrap() + 1;
    let size: usize = String::from_utf8_lossy(&bytes[head_end..count_end])
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    for n in 0..size {
        let entry = &bytes[count_end + 20 * n..count_end + 20 * (n + 1)];
        assert!(entry.ends_with(b"\r\n"), "entries are 20 bytes with CR LF");
        if entry[17] == b'n' {
            let at: usize = String::from_utf8_lossy(&entry[..10]).parse().unwrap();
            let head = format!("{n} 0 obj");
            assert!(
                bytes[at..].starts_with(head.as_bytes()),
                "object {n} at {at}"
            );
        }
    }
    assert!(
        bytes[count_end + 20 * size..].starts_with(b"trailer"),
        "trailer"
    );
}

fn deref<'a>(doc: &'a Document, o: &'a Object) -> &'a Object {
    match o {
        Object::Reference(id) => doc.get_object(*id).unwrap(),
        o => o,
    }
}

fn deref_dict<'a>(doc: &'a Document, o: &'a Object) -> &'a Dictionary {
    deref(doc, o).as_dict().unwrap()
}

fn deref_stream<'a>(doc: &'a Document, o: &'a Object) -> &'a lopdf::Stream {
    deref(doc, o).as_stream().unwrap()
}

fn name(o: &Object) -> &[u8] {
    o.as_name().unwrap()
}

fn rect(o: &Object) -> [f32; 4] {
    let a = o.as_array().unwrap();
    assert_eq!(a.len(), 4);
    std::array::from_fn(|i| a[i].as_float().unwrap())
}

fn inside(a: &[f32; 4], b: &[f32; 4]) -> bool {
    let e = 1e-3;
    a[0] >= b[0] - e && a[1] >= b[1] - e && a[2] <= b[2] + e && a[3] <= b[3] + e
}
