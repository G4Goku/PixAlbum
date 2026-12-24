//! Library errors, mapped onto the shared `album_core::Error` codes at the crate boundary.

use album_catalog::CatalogError;
use album_doc::DocError;

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Doc(#[from] DocError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A request that cannot be done, in words for the user.
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    NotFound(String),
}

pub type Result<T, E = LibraryError> = std::result::Result<T, E>;

impl From<LibraryError> for album_core::Error {
    fn from(err: LibraryError) -> Self {
        match err {
            LibraryError::Catalog(e) => e.into(),
            LibraryError::Doc(e) => e.into(),
            LibraryError::Io(e) => album_core::Error::Io(e),
            LibraryError::Invalid(m) => album_core::Error::InvalidInput(m),
            LibraryError::NotFound(m) => album_core::Error::NotFound(m),
        }
    }
}
