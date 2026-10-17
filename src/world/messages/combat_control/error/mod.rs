use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding, validating, or encoding a combat-control body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CombatControlError {
    /// Truncated input or forbidden trailing bytes.
    #[error("combat-control body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation, capacity, or checked-size failure.
    #[error("combat-control body write failed: {0}")]
    Write(#[from] WriteError),
    /// GUID or wire-string primitive failure.
    #[error("combat-control body primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A counted vector cannot be represented by its one-byte wire count.
    #[error("{field} count {actual} exceeds u8 wire limit")]
    CountOverflow {
        /// Semantic vector whose count cannot be encoded.
        field: &'static str,
        /// Actual element count.
        actual: usize,
    },
    /// Two vectors selected by one count have different lengths.
    #[error("{field} count mismatch: expected {expected}, got {actual}")]
    CountMismatch {
        /// Semantic vector that disagrees with the primary count.
        field: &'static str,
        /// Required length from the primary vector.
        expected: usize,
        /// Actual length of the conditional vector.
        actual: usize,
    },
    /// Conditional data presence does not match its raw hit-info flag.
    #[error("{field} presence mismatch for hit-info mask {mask:#010x}")]
    ConditionalDataMismatch {
        /// Hit-info field whose conditional branch is inconsistent.
        field: &'static str,
        /// Complete raw hit-info mask.
        mask: u32,
    },
    /// Checked encoded-size calculation overflowed.
    #[error("encoded length overflow for {field}")]
    LengthOverflow {
        /// Semantic length calculation that overflowed.
        field: &'static str,
    },
    /// Owned vector allocation failed while decoding a count-bounded field.
    #[error("allocation failed while decoding {field}: {source}")]
    Allocation {
        /// Semantic vector being allocated.
        field: &'static str,
        /// Allocator failure.
        #[source]
        source: TryReserveError,
    },
}
