//! Proof rounds: what each proof sent to the client held, kept in the project bundle as
//! `proofs/<album id>.json` beside the export settings, outside the album's undo.

use std::path::{Path, PathBuf};

use album_doc::{Element, Spread};
use serde::{Deserialize, Serialize};

use crate::feedback::ClientFile;

/// Every proof made of one album, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProofBook {
    pub rounds: Vec<ProofRound>,
    /// The client's comments files, as imported (Step 11.2).
    pub feedback: Vec<ClientFile>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofRound {
    /// 1 for the first proof of the album.
    pub n: u32,
    /// Ties a comments file to the proof it answers.
    pub id: String,
    pub at_ms: f64,
    /// The album version saved with the proof (its file name).
    pub version: String,
    /// The proof's folder and zip.
    pub folder: String,
    pub zip: String,
    pub pages: Vec<ProofPage>,
}

/// One page of a proof: the cover (`spread: None`) or a spread, with a hash of its content
/// then, to tell what changed since.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofPage {
    pub spread: Option<u32>,
    pub hash: String,
}

impl ProofBook {
    /// The number the next proof takes.
    pub fn next_round(&self) -> u32 {
        self.rounds.iter().map(|r| r.n).max().unwrap_or(0) + 1
    }

    pub fn latest(&self) -> Option<&ProofRound> {
        self.rounds.iter().max_by_key(|r| r.n)
    }
}

/// A hash of what the spread shows: its elements and background, photos by fingerprint.
///
/// What the client never sees does not count: an album design's sample words and its record.
pub fn spread_hash(spread: &Spread) -> String {
    let sample = |e: &Element| matches!(e, Element::Text(t) if t.sample);
    if spread.design.is_none() && !spread.elements.iter().any(sample) {
        return hash_of(spread);
    }
    let mut seen = spread.clone();
    seen.design = None;
    seen.elements.retain(|e| !sample(e));
    hash_of(&seen)
}

pub(crate) fn hash_of<T: Serialize>(value: &T) -> String {
    let json = serde_json::to_vec(value).unwrap_or_default();
    blake3::hash(&json).to_hex()[..32].to_owned()
}

/// An id for round `n` of the album, made at `at_ms`.
pub fn proof_id(album_id: &str, n: u32, at_ms: f64) -> String {
    hash_of(&(album_id, n, at_ms))
}

fn book_path(bundle_root: &Path, album_id: &str) -> Option<PathBuf> {
    let ok = (1..=40).contains(&album_id.len())
        && album_id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    ok.then(|| bundle_root.join("proofs").join(format!("{album_id}.json")))
}

/// The album's proofs; none when the file is missing or does not read.
pub fn load_book(bundle_root: &Path, album_id: &str) -> ProofBook {
    book_path(bundle_root, album_id)
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Saves the album's proofs (write, then rename).
pub fn save_book(bundle_root: &Path, album_id: &str, book: &ProofBook) -> std::io::Result<()> {
    let path = book_path(bundle_root, album_id)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "not an album id"))?;
    let json = serde_json::to_vec_pretty(book).map_err(std::io::Error::other)?;
    album_doc::write_atomic(&path, &json)
}

#[cfg(test)]
mod tests {
    use album_doc::album_from_json;

    use super::*;

    fn round(n: u32) -> ProofRound {
        ProofRound {
            n,
            id: proof_id("a1", n, 5.0),
            at_ms: 5.0,
            version: "v.json".into(),
            folder: format!("Album proof {n}"),
            zip: format!("Album proof {n}.zip"),
            pages: vec![ProofPage {
                spread: Some(3),
                hash: "h".into(),
            }],
        }
    }

    #[test]
    fn rounds_count_up_and_the_book_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut book = load_book(dir.path(), "a1");
        assert_eq!(book, ProofBook::default());
        assert_eq!(book.next_round(), 1);
        book.rounds.push(round(1));
        book.rounds.push(round(2));
        save_book(dir.path(), "a1", &book).unwrap();
        let back = load_book(dir.path(), "a1");
        assert_eq!(back, book);
        assert_eq!(back.next_round(), 3);
        assert_eq!(back.latest().unwrap().n, 2);
        assert_ne!(round(1).id, round(2).id);
    }

    #[test]
    fn an_unreadable_book_or_a_bad_id_is_no_rounds() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("proofs")).unwrap();
        std::fs::write(dir.path().join("proofs/a1.json"), b"{nope").unwrap();
        assert!(load_book(dir.path(), "a1").rounds.is_empty());
        assert!(load_book(dir.path(), "../x").rounds.is_empty());
        assert!(save_book(dir.path(), "../x", &ProofBook::default()).is_err());
    }

    #[test]
    fn a_spread_hash_follows_its_content() {
        let bytes = include_bytes!("../../../fixtures/render/album.json");
        let album = album_from_json(bytes).unwrap();
        let again = album_from_json(bytes).unwrap();
        let first = spread_hash(&album.spreads[2]);
        assert_eq!(first, spread_hash(&again.spreads[2]));
        assert_ne!(first, spread_hash(&album.spreads[3]));
        let mut changed = album.spreads[2].clone();
        changed.elements.pop();
        assert_ne!(first, spread_hash(&changed));

        let mut design = album.spreads[2].clone();
        design.design = Some(album_doc::DesignMark::default());
        let mut words =
            album_doc::TextBox::new(900, design.elements[0].rect(), "Names", "Lora", 18.0);
        words.sample = true;
        design.elements.push(Element::Text(words.clone()));
        assert_eq!(
            first,
            spread_hash(&design),
            "sample words are not on the page"
        );
        words.sample = false;
        design.elements.pop();
        design.elements.push(Element::Text(words));
        assert_ne!(first, spread_hash(&design));
    }
}
