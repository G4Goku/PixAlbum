//! Album document errors, mapped onto the shared `album_core::Error` codes at the crate boundary.

use album_core::Error;

#[derive(Debug, thiserror::Error)]
pub enum DocError {
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),
    /// The file is not a readable album (bad JSON, missing fields, broken ids).
    #[error("the album file is damaged: {0}")]
    Damaged(String),
    #[error(
        "this album was saved by a newer PixAlbum (format {found}; this version reads up to {known}). Update PixAlbum to open it."
    )]
    TooNew { found: u32, known: u32 },
    /// A request that cannot be done as asked; the message says why.
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    NotFound(String),
}

pub type Result<T, E = DocError> = std::result::Result<T, E>;

impl DocError {
    pub(crate) fn damaged(err: impl std::fmt::Display) -> Self {
        Self::Damaged(err.to_string())
    }
}

impl From<DocError> for Error {
    fn from(err: DocError) -> Self {
        match err {
            DocError::Io(io) => Error::Io(io),
            DocError::Invalid(m) => Error::InvalidInput(m),
            DocError::NotFound(m) => Error::NotFound(m),
            e @ DocError::TooNew { .. } => Error::Unsupported(e.to_string()),
            e @ DocError::Damaged(_) => Error::InvalidInput(e.to_string()),
        }
    }
}
