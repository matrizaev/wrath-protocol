use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::movement::info::MovementInfoError;

/// Complete player movement body failure; no partial value or output escapes.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PlayerMovementError {
    /// Complete-body boundary failure.
    #[error("player movement body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output length or reservation failure.
    #[error("player movement body write failed: {0}")]
    Write(#[from] WriteError),
    /// Packed mover GUID failure.
    #[error("player movement GUID failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Nested mask-selected movement record failure.
    #[error("movement information for opcode {opcode:#06x} failed: {source}")]
    Movement {
        /// Native opcode, without header-width narrowing.
        opcode: u32,
        /// Original typed nested failure.
        #[source]
        source: MovementInfoError,
    },
}
