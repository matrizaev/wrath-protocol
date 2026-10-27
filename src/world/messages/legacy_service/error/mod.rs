use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a legacy service message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LegacyServiceError {
    /// Input was truncated or contained forbidden trailing bytes.
    #[error("legacy service body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output reservation or writing failed; no partial bytes are exposed.
    #[error("legacy service body write failed: {0}")]
    Write(#[from] WriteError),
}
