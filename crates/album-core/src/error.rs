//! The one error type of the Rust core, and its wire form for the UI and MCP clients.

use serde::Serialize;
use specta::Type;

/// Stable, machine-readable error codes. The UI and MCP clients branch on these, never on text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Io,
    InvalidInput,
    NotFound,
    /// The target already exists or the current state does not allow the action.
    Conflict,
    /// A file type or feature this version cannot handle yet.
    Unsupported,
    Internal,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("not supported yet: {0}")]
    Unsupported(String),
    #[error("internal error: {0}")]
    Internal(String),
}

impl Error {
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Io(_) => ErrorCode::Io,
            Self::InvalidInput(_) => ErrorCode::InvalidInput,
            Self::NotFound(_) => ErrorCode::NotFound,
            Self::Conflict(_) => ErrorCode::Conflict,
            Self::Unsupported(_) => ErrorCode::Unsupported,
            Self::Internal(_) => ErrorCode::Internal,
        }
    }

    /// Wraps any displayable error as an internal error.
    pub fn internal(err: impl std::fmt::Display) -> Self {
        Self::Internal(err.to_string())
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// What crosses the IPC boundary: `{ code, message }`. Commands return `Result<T, IpcError>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct IpcError {
    pub code: ErrorCode,
    pub message: String,
}

impl From<Error> for IpcError {
    fn from(err: Error) -> Self {
        tracing::warn!(code = ?err.code(), "{err}");
        Self {
            code: err.code(),
            message: err.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_serialises_as_code_and_message() {
        let err: IpcError = Error::NotFound("photo p0412".into()).into();
        let json = serde_json::to_value(&err).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "code": "not_found", "message": "not found: photo p0412" })
        );
    }

    #[test]
    fn io_errors_map_to_io_code() {
        let err: Error = std::io::Error::other("disk full").into();
        assert_eq!(err.code(), ErrorCode::Io);
    }
}
