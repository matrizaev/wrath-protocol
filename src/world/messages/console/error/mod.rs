//! Typed failures for console message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a console message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConsoleError {
    /// Truncated input or forbidden trailing bytes.
    #[error("console body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("console body write failed: {0}")]
    Write(#[from] WriteError),
}
