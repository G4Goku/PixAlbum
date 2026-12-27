//! Print export: turns an album into files a lab accepts, at the best quality the originals
//! allow. See `docs/steps/step-06-export.md` for the original-quality contract.

mod budget;
pub mod compose;
pub mod cover;
pub mod encode;
pub mod folder;
pub mod lab;
pub mod layer;
pub mod manifest;
pub mod naming;
pub mod output;
pub mod pdf;
pub mod preflight;
pub mod printer;
pub mod profiles;
pub mod proof;
pub mod report;
pub mod resample;
pub mod run;
pub mod run_pdf;
pub mod settings;
pub mod source;
pub mod spread;
pub mod tone;
pub mod zip;

pub use profiles::ColorProfile;

/// Why an export step failed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("colour profile: {0}")]
    Profile(String),
    #[error("could not read the original: {0}")]
    Decode(String),
    #[error("could not resize the photo: {0}")]
    Resize(String),
    #[error("the album has no spread {0}")]
    NoSpread(usize),
    #[error("the original of photo {0} is missing")]
    Missing(u32),
    #[error("the original of photo {0} could not be read: {1}")]
    Unreadable(u32, String),
    #[error("render: {0}")]
    Render(String),
    #[error("could not encode the file: {0}")]
    Encode(String),
    #[error("could not write the file: {0}")]
    Write(String),
    #[error("{0}")]
    Settings(String),
    #[error("the export was cancelled")]
    Cancelled,
}
