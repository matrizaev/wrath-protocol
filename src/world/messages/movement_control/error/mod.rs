use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::movement::info::MovementInfoError;

/// Failure decoding or encoding a reviewed movement-control body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MovementControlError {
    /// Truncation or forbidden trailing bytes, with byte-offset context.
    #[error("movement-control body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or writing failed; no partial bytes escape.
    #[error("movement-control body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire primitive (packed GUID or position vector) failed.
    #[error("movement-control primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Nested movement failed, retaining its enclosing opcode and source.
    #[error("movement-control opcode {opcode:#06x} movement failed: {source}")]
    Movement {
        /// Enclosing native opcode.
        opcode: u32,
        /// Original conditional-field or byte failure.
        #[source]
        source: MovementInfoError,
    },
}
