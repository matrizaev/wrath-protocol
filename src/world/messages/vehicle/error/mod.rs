use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::movement::info::MovementInfoError;

/// Failure decoding or encoding a reviewed vehicle-message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VehicleError {
    /// Truncated input or forbidden trailing bytes.
    #[error("vehicle body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation, capacity, or checked-size failure.
    #[error("vehicle body write failed: {0}")]
    Write(#[from] WriteError),
    /// Packed GUID primitive failure.
    #[error("vehicle body primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Nested movement failure, retaining enclosing opcode and source.
    #[error("vehicle opcode {opcode:#06x} movement failed: {source}")]
    Movement {
        /// Enclosing native opcode.
        opcode: u32,
        /// Original movement decoding or writing failure.
        #[source]
        source: MovementInfoError,
    },
}
