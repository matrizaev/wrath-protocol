use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a complete query body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum QueryError {
    /// Truncated input or forbidden trailing bytes.
    #[error("query body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output reservation or writing failed; no partial output escapes.
    #[error("query body write failed: {0}")]
    Write(#[from] WriteError),
}
