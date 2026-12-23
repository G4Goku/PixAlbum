//! Library errors, mapped onto the shared `album_core::Error` codes at the crate boundary.

use album_catalog::CatalogError;

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
}

pub type Result<T, E = LibraryError> = std::result::Result<T, E>;

impl From<LibraryError> for album_core::Error {
    fn from(err: LibraryError) -> Self {
        match err {
            LibraryError::Catalog(e) => e.into(),
        }
    }
}
