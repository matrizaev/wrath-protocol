//! Typed failures for presentation message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a presentation message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PresentationError {
    /// Truncated input or forbidden trailing bytes.
    #[error("presentation body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("presentation body write failed: {0}")]
    Write(#[from] WriteError),
}
