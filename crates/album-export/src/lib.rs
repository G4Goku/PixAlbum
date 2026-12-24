//! Print export: turns an album into files a lab accepts, at the best quality the originals
//! allow. See `docs/steps/step-06-export.md` for the original-quality contract.

pub mod lab;
pub mod layer;
pub mod profiles;
pub mod resample;
pub mod source;

/// Why an export step failed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("colour profile: {0}")]
    Profile(String),
    #[error("could not read the original: {0}")]
    Decode(String),
    #[error("could not resize the photo: {0}")]
    Resize(String),
}
