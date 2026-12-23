//! Catalog errors, mapped onto the shared `album_core::Error` codes at the crate boundary.

use album_core::Error;

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    InvalidName(String),
    #[error("{0}")]
    NotAProject(String),
    #[error("the project file is damaged: {0}")]
    Manifest(String),
    #[error("{0}")]
    Exists(String),
    #[error(
        "this project was saved by a newer PixAlbum (format {found}; this version reads up to {known}). Update PixAlbum to open it."
    )]
    TooNew { found: u32, known: u32 },
    #[error("{0}")]
    InvalidMark(String),
    /// A request that cannot be done as asked; the message says why.
    #[error("{0}")]
    Invalid(String),
    #[error("photo id {0} is out of range")]
    IdRange(i64),
    #[error(transparent)]
    Filter(#[from] crate::filter::FilterError),
}

pub type Result<T, E = CatalogError> = std::result::Result<T, E>;

impl From<CatalogError> for Error {
    fn from(err: CatalogError) -> Self {
        match err {
            CatalogError::Io(io) => Error::Io(io),
            CatalogError::InvalidName(m) => Error::InvalidInput(m),
            CatalogError::InvalidMark(m) => Error::InvalidInput(m),
            CatalogError::Invalid(m) => Error::InvalidInput(m),
            CatalogError::NotAProject(m) => Error::NotFound(m),
            CatalogError::Exists(m) => Error::Conflict(m),
            e @ CatalogError::TooNew { .. } => Error::Unsupported(e.to_string()),
            e @ CatalogError::Manifest(_) => Error::InvalidInput(e.to_string()),
            e @ CatalogError::Db(_) => Error::Internal(e.to_string()),
            e @ CatalogError::IdRange(_) => Error::Internal(e.to_string()),
            CatalogError::Filter(e @ crate::filter::FilterError::NotYet(_)) => {
                Error::Unsupported(e.to_string())
            }
            CatalogError::Filter(e) => Error::InvalidInput(e.to_string()),
        }
    }
}
