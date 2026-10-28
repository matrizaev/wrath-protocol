use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding an admitted diagnostic message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DiagnosticError {
    /// Truncated input or forbidden trailing bytes.
    #[error("diagnostic body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure; no partial output escapes.
    #[error("diagnostic body write failed: {0}")]
    Write(#[from] WriteError),
}
