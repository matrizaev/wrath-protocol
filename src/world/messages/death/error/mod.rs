use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a death and resurrection message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DeathError {
    /// Truncated input or forbidden trailing bytes.
    #[error("death body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("death body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared GUID, sized-NUL, or vector primitive failure.
    #[error("death primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Encoded body length arithmetic overflowed.
    #[error("death body length overflow for {field}")]
    LengthOverflow {
        /// Length component being calculated.
        field: &'static str,
    },
}
