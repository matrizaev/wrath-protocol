//! Typed failures for opaque Warden message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure while copying a Warden body remainder into or out of owned storage.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum WardenError {
    /// The input remainder could not be copied into an owned message.
    #[error("Warden body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation failed while preparing a body.
    #[error("Warden body write failed: {0}")]
    Write(#[from] WriteError),
}
