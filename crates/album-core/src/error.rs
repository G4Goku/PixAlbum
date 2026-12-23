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

    /// The text people see. Input, not-found, conflict and unsupported messages are written for
    /// them already; file and internal errors keep their prefix so they read as faults.
    pub fn user_message(&self) -> String {
        match self {
            Self::InvalidInput(m)
            | Self::NotFound(m)
            | Self::Conflict(m)
            | Self::Unsupported(m) => m.clone(),
            Self::Io(_) | Self::Internal(_) => self.to_string(),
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
            message: err.user_message(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_serialises_as_code_and_message() {
        let err: IpcError = Error::NotFound("Photo 412 is not in this project.".into()).into();
        let json = serde_json::to_value(&err).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "code": "not_found", "message": "Photo 412 is not in this project." })
        );
    }

    #[test]
    fn io_errors_map_to_io_code() {
        let err: Error = std::io::Error::other("disk full").into();
        assert_eq!(err.code(), ErrorCode::Io);
        assert_eq!(IpcError::from(err).message, "file error: disk full");
    }
}
