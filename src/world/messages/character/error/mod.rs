use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure while decoding or preparing character-screen message bodies.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CharacterError {
    /// Shared checked-reader failure.
    #[error("character message read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("character message write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared lossless wire primitive failed.
    #[error("character message wire value failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A count cannot fit its native wire integer.
    #[error("{field} count {actual} exceeds its wire maximum {maximum}")]
    CountOverflow {
        /// Counted field.
        field: &'static str,
        /// Actual element count.
        actual: usize,
        /// Largest representable element count.
        maximum: usize,
    },
    /// The declared character count cannot fit the remaining minimum record bytes.
    #[error(
        "character count {count} cannot fit {available} bytes at {minimum_record_bytes} bytes per record"
    )]
    CharacterCountInfeasible {
        /// Raw character count.
        count: u8,
        /// Bytes remaining after the count byte.
        available: usize,
        /// Minimum encoded size of one record, including an empty name terminator.
        minimum_record_bytes: usize,
    },
    /// A selected service result and its conditional character data disagree.
    #[error(
        "character service result {result:#04x} disagrees with success-data presence {has_data}"
    )]
    ServiceTailMismatch {
        /// Raw result selector.
        result: u8,
        /// Whether success-only data was supplied.
        has_data: bool,
    },
    /// A checked character-body size calculation overflowed.
    #[error("character message length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size could not be represented.
        field: &'static str,
    },
    /// Owned character enumeration storage could not be reserved.
    #[error("could not reserve character enumeration storage")]
    Allocation {
        /// Allocation error returned by the standard library.
        #[source]
        source: TryReserveError,
    },
}
