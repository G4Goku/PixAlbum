//! Ratings, colour labels and keywords from XMP, embedded in a photo or in a `.xmp` sidecar.
//! Only the Adobe `xmp:` properties are read: `MicrosoftPhoto:Rating` uses a 0–99 scale.

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct XmpInfo {
    /// 0–5, or -1 for rejected (Bridge and others write -1).
    pub rating: Option<i8>,
    /// red | yellow | green | blue | purple
    pub label: Option<String>,
    pub keywords: Vec<String>,
}

impl XmpInfo {
    /// Values in `self` win and the rest come from `base`: a sidecar over the embedded packet, as
    /// Lightroom does.
    pub fn or(self, base: XmpInfo) -> XmpInfo {
        XmpInfo {
            rating: self.rating.or(base.rating),
            label: self.label.or(base.label),
            keywords: if self.keywords.is_empty() {
                base.keywords
            } else {
                self.keywords
            },
        }
    }
}

pub fn parse(packet: &str) -> XmpInfo {
    let mut info = XmpInfo::default();
    let mut reader = Reader::from_str(packet);
    let mut open: Vec<String> = Vec::new();
    let mut text = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                read_attributes(&e, &mut info);
                open.push(e.name().as_ref().to_string());
                text.clear();
            }
            Ok(Event::Empty(e)) => read_attributes(&e, &mut info),
            Ok(Event::Text(t)) => text.push_str(&t),
            Ok(Event::CData(t)) => text.push_str(&t),
            Ok(Event::GeneralRef(r)) => {
                if let Ok(Some(c)) = r.resolve_char_ref() {
                    text.push(c);
                } else if let Some(s) = resolve_predefined_entity(&r) {
                    text.push_str(s);
                }
            }
            Ok(Event::End(_)) => {
                match open.pop().as_deref() {
                    Some("xmp:Rating" | "xap:Rating") => set_rating(&mut info, &text),
                    Some("xmp:Label" | "xap:Label") => set_label(&mut info, &text),
                    Some("rdf:li")
                        if open.last().is_some_and(|p| p == "rdf:Bag")
                            && open.iter().any(|p| p == "dc:subject") =>
                    {
                        add_keyword(&mut info, &text);
                    }
                    _ => {}
                }
                text.clear();
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                tracing::debug!(%err, "XMP packet is not well-formed; keeping what was read");
                break;
            }
            Ok(_) => {}
        }
    }
    info
}

fn read_attributes(e: &BytesStart<'_>, info: &mut XmpInfo) {
    for attr in e.attributes().flatten() {
        let Ok(value) = attr.normalized_value(XmlVersion::Implicit1_0) else {
            continue;
        };
        match attr.key.as_ref() {
            "xmp:Rating" | "xap:Rating" => set_rating(info, &value),
            "xmp:Label" | "xap:Label" => set_label(info, &value),
            _ => {}
        }
    }
}

fn set_rating(info: &mut XmpInfo, value: &str) {
    if let Ok(n) = value.trim().parse::<f64>() {
        let n = n.round();
        if (-1.0..=5.0).contains(&n) {
            info.rating = Some(n as i8);
        }
    }
}

fn set_label(info: &mut XmpInfo, value: &str) {
    let label = value.trim().to_ascii_lowercase();
    if matches!(
        label.as_str(),
        "red" | "yellow" | "green" | "blue" | "purple"
    ) {
        info.label = Some(label);
    }
}

fn add_keyword(info: &mut XmpInfo, value: &str) {
    let keyword = value.trim();
    let new = !info
        .keywords
        .iter()
        .any(|k| k.eq_ignore_ascii_case(keyword));
    if !keyword.is_empty() && new {
        info.keywords.push(keyword.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_attribute_form() {
        let info = parse(&crate::testkit::xmp_packet(
            Some(4),
            Some("Red"),
            &["Bride", "Haldi & Mehndi"],
        ));
        assert_eq!(info.rating, Some(4));
        assert_eq!(info.label.as_deref(), Some("red"));
        assert_eq!(info.keywords, ["Bride", "Haldi & Mehndi"]);
    }

    #[test]
    fn reads_element_form_and_rejects() {
        let packet = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
            <rdf:Description xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:MicrosoftPhoto="http://ns.microsoft.com/photo/1.0/" MicrosoftPhoto:Rating="75">
              <xmp:Rating>-1</xmp:Rating>
              <xmp:Label>Purple</xmp:Label>
            </rdf:Description></rdf:RDF></x:xmpmeta>"#;
        let info = parse(packet);
        assert_eq!(info.rating, Some(-1));
        assert_eq!(info.label.as_deref(), Some("purple"));
        assert!(info.keywords.is_empty());
    }

    #[test]
    fn ignores_unknown_labels_and_bad_ratings_and_survives_broken_xml() {
        let info = parse(
            r#"<rdf:Description xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmp:Rating="9" xmp:Label="Approved"/>"#,
        );
        assert_eq!(info, XmpInfo::default());
        assert_eq!(parse("<oops").rating, None);
    }

    #[test]
    fn sidecar_values_win_over_embedded_ones() {
        let sidecar = XmpInfo {
            rating: Some(5),
            ..XmpInfo::default()
        };
        let embedded = XmpInfo {
            rating: Some(2),
            label: Some("blue".into()),
            keywords: vec!["Stage".into()],
        };
        let merged = sidecar.or(embedded);
        assert_eq!(merged.rating, Some(5));
        assert_eq!(merged.label.as_deref(), Some("blue"));
        assert_eq!(merged.keywords, ["Stage"]);
    }
}
