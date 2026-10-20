//! Typed failures for social and stand-state message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a social message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SocialError {
    /// Truncated input or forbidden trailing bytes.
    #[error("social body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("social body write failed: {0}")]
    Write(#[from] WriteError),
}
