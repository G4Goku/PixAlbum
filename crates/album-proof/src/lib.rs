//! Client proofs (Step 11): an album sent to the client as low-resolution, watermarked pages
//! in one offline flipbook page, numbered in rounds that the project bundle remembers.

pub mod carousel;
pub mod contact;
pub mod feedback;
pub mod flipbook;
pub mod package;
pub mod round;
pub mod share;
pub mod status;

pub use feedback::{ClientFile, Comment, Imported, PageNotes, Verdict};
pub use package::{Made, ProofJob, ProofProgress, make, page_count};
pub use round::{ProofBook, ProofPage, ProofRound, load_book, proof_id, save_book, spread_hash};
pub use status::{AlbumApproval, AlbumStatus, PageState, PageStatus, status};

#[derive(Debug, thiserror::Error)]
pub enum ProofError {
    #[error("the proof was stopped")]
    Cancelled,
    #[error("could not draw {0}: {1}")]
    Render(String, String),
    #[error("could not write the files: {0}")]
    Write(String),
    /// A comments file that cannot be imported, and why.
    #[error("{0}")]
    Comments(String),
}

impl From<std::io::Error> for ProofError {
    fn from(e: std::io::Error) -> Self {
        Self::Write(e.to_string())
    }
}
