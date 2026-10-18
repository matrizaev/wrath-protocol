//! Typed failures for gossip message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a gossip message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GossipError {
    /// Truncated input or forbidden trailing bytes.
    #[error("gossip body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("gossip body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared GUID primitive failure.
    #[error("gossip primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
}
