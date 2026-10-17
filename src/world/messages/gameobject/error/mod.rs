use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a reviewed gameobject-message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GameObjectError {
    /// Truncated input or forbidden trailing bytes.
    #[error("gameobject body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation, capacity, or checked-size failure.
    #[error("gameobject body write failed: {0}")]
    Write(#[from] WriteError),
    /// Full/packed GUID or sized-NUL primitive failure.
    #[error("gameobject body primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
}
