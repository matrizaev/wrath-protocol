//! Typed failures for progression message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a progression message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ProgressionError {
    /// Truncated input or forbidden trailing bytes.
    #[error("progression body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("progression body write failed: {0}")]
    Write(#[from] WriteError),
    /// Allocation failed after count feasibility checks.
    #[error("allocation failed for `{field}`: {source}")]
    Allocation {
        /// Counted field that required storage.
        field: &'static str,
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// Declared count cannot be represented as this platform's `usize`.
    #[error("declared count {count} for `{field}` exceeds platform capacity")]
    CountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Raw u32 count from the wire.
        count: u32,
    },
    /// Encoded collection length does not fit its u32 wire count.
    #[error("element count {count} for `{field}` does not fit u32")]
    ElementCountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Collection length.
        count: usize,
    },
    /// Declared records cannot fit in remaining complete-body bytes.
    #[error("count {count} for `{field}` needs {record_bytes} bytes, {available} remain")]
    CountInfeasible {
        /// Counted field name.
        field: &'static str,
        /// Raw u32 count from the wire.
        count: u32,
        /// Required bytes after checked multiplication.
        record_bytes: usize,
        /// Available bytes after the count field.
        available: usize,
    },
    /// A boolean byte has a value other than zero or one.
    #[error("invalid boolean {value} in `{field}`")]
    InvalidBoolean {
        /// Boolean field name.
        field: &'static str,
        /// Raw input byte.
        value: u8,
    },
    /// XP selector and conditional detail presence disagree.
    #[error("XP selector {selector} disagrees with conditional field `{field}`")]
    ConditionalMismatch {
        /// Conditional field name.
        field: &'static str,
        /// Raw selector byte.
        selector: u8,
    },
    /// Checked size calculation overflowed.
    #[error("size overflow for `{field}`")]
    LengthOverflow {
        /// Size calculation context.
        field: &'static str,
    },
}
