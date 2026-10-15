use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a complete liveness body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LivenessError {
    /// Truncated input or forbidden trailing bytes, with byte progress context.
    #[error("liveness body read failed: {0}")]
    Read(#[from] ReadError),
    /// Checked output reservation or writing failed; no partial output escapes.
    #[error("liveness body write failed: {0}")]
    Write(#[from] WriteError),
}
