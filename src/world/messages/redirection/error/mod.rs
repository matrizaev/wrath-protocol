use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a legacy redirection message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RedirectionError {
    /// Input was truncated or contained forbidden trailing bytes.
    #[error("redirection body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output reservation or writing failed; no partial bytes are exposed.
    #[error("redirection body write failed: {0}")]
    Write(#[from] WriteError),
    /// A validated wire primitive could not be read, written, or sized.
    #[error("redirection body primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
}
