use super::*;
use crate::xmp;

const LIGHTROOM: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="Adobe XMP Core 7.0">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:dc="http://purl.org/dc/elements/1.1/"
    xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/"
    xmp:Rating="2"
    xmp:Label="Blue"
    crs:Exposure2012="+0.35">
   <dc:subject>
    <rdf:Bag>
     <rdf:li>Bride &amp; Groom</rdf:li>
     <rdf:li>Stage</rdf:li>
    </rdf:Bag>
   </dc:subject>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#;

#[test]
fn makes_a_minimal_sidecar() {
    let text = with_marks(None, 4, Some("red")).unwrap();
    let info = xmp::parse(&text);
    assert_eq!(info.rating, Some(4));
    assert_eq!(info.label.as_deref(), Some("red"));
    assert!(text.contains("xmp:Label=\"Red\""));

    let rejected = xmp::parse(&with_marks(Some("  "), -1, None).unwrap());
    assert_eq!((rejected.rating, rejected.label), (Some(-1), None));
}

#[test]
fn changes_only_rating_and_label() {
    let text = with_marks(Some(LIGHTROOM), 5, Some("green")).unwrap();
    let info = xmp::parse(&text);
    assert_eq!(info.rating, Some(5));
    assert_eq!(info.label.as_deref(), Some("green"));
    assert_eq!(info.keywords, ["Bride & Groom", "Stage"]);
    assert!(text.contains(r#"crs:Exposure2012="+0.35""#));
    assert!(text.contains("x:xmptk=\"Adobe XMP Core 7.0\""));
    assert!(
        text.contains("Bride &amp; Groom"),
        "escapes stay as they were"
    );
    assert_eq!(text.matches("xmp:Rating").count(), 1);
    assert_eq!(
        text.matches("xmlns:xmp=").count(),
        1,
        "no second declaration"
    );

    let cleared = with_marks(Some(&text), 0, None).unwrap();
    assert!(!cleared.contains("xmp:Label"));
    assert_eq!(xmp::parse(&cleared).rating, Some(0));
}

#[test]
fn replaces_element_forms_and_old_prefixes() {
    let old = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description rdf:about="" xmlns:xap="http://ns.adobe.com/xap/1.0/" xap:Label="Purple">
<xap:Rating>3</xap:Rating>
</rdf:Description>
<rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/"><xmp:Rating>1</xmp:Rating></rdf:Description>
</rdf:RDF></x:xmpmeta>"#;
    let text = with_marks(Some(old), 4, Some("yellow")).unwrap();
    assert!(!text.contains("xap:Rating") && !text.contains("xap:Label"));
    assert_eq!(text.matches("Rating").count(), 1, "{text}");
    let info = xmp::parse(&text);
    assert_eq!(
        (info.rating, info.label.as_deref()),
        (Some(4), Some("yellow"))
    );
}

#[test]
fn keeps_a_byte_order_mark() {
    let text = with_marks(Some(&format!("\u{feff}{LIGHTROOM}")), 1, None).unwrap();
    assert!(text.starts_with('\u{feff}'));
    assert!(text[3..].starts_with("<x:xmpmeta"));
}

#[test]
fn refuses_what_it_cannot_safely_change() {
    assert!(matches!(
        with_marks(Some("<x:xmpmeta><rdf:RDF></x:xmpmeta>"), 1, None),
        Err(XmpWriteError::Parse(_))
    ));
    assert!(matches!(
        with_marks(Some("<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"/>"), 1, None),
        Err(XmpWriteError::NoDescription)
    ));
}
