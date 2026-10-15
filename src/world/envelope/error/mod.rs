use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::compression::CompressionError;

/// Failure while reading or preparing a build-12340 compression/movement envelope.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EnvelopeError {
    /// Shared checked input reader failed.
    #[error("world envelope read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared fallible output buffer failed.
    #[error("world envelope preparation failed: {0}")]
    Write(#[from] WriteError),
    /// Bounded zlib operation failed.
    #[error("world envelope zlib operation failed: {0}")]
    Compression(#[from] CompressionError),
    /// A declared nested region does not match the enclosing input boundary.
    #[error("nested region declares {declared} bytes, but {available} bytes remain")]
    RegionLengthMismatch {
        /// Declared region length, excluding its own prefix where applicable.
        declared: u32,
        /// Bytes available inside the enclosing body.
        available: usize,
    },
    /// Inflated output length differs from its leading declaration.
    #[error("inflated body declares {declared} bytes, actual length is {actual}")]
    InflatedLengthMismatch {
        /// Declared inflated length.
        declared: u32,
        /// Actual inflated output length.
        actual: usize,
    },
    /// Mini-message length is too short to hold its u16 opcode.
    #[error("mini-message length {length} is smaller than two-byte opcode")]
    MiniMoveLengthTooShort {
        /// Declared mini-message length, excluding its own u8 prefix.
        length: u8,
    },
    /// Mini-message payload plus its opcode exceeds the u8 length field.
    #[error("mini-message opcode and {body_length} body bytes exceed maximum {maximum}")]
    MiniMoveTooLong {
        /// Opcode-specific body length.
        body_length: usize,
        /// Largest allowed opcode-specific body length.
        maximum: usize,
    },
    /// Owned mini-message list allocation failed.
    #[error("could not reserve mini-message list")]
    MiniMoveAllocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Owned mini-message body allocation failed.
    #[error("could not reserve mini-message body")]
    MiniMoveBodyAllocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked envelope length arithmetic or narrowing conversion failed.
    #[error("world envelope length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose length arithmetic failed.
        field: &'static str,
    },
}
