//! Typed failures for calendar message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding, validating, sizing, or encoding a calendar body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CalendarError {
    /// Bounded body reader failure, including truncation and trailing bytes.
    #[error("calendar body read failed: {0}")]
    Read(#[from] ReadError),
    /// Checked output writer failure.
    #[error("calendar body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire primitive failure, including packed-GUID failures.
    #[error("calendar wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Collection allocation failed after record feasibility checks.
    #[error("could not reserve `{field}` records: {source}")]
    Allocation {
        /// Collection that required storage.
        field: &'static str,
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// Checked body-size arithmetic overflowed.
    #[error("calendar body size overflowed for `{field}`")]
    LengthOverflow {
        /// Field or operation whose size calculation overflowed.
        field: &'static str,
    },
    /// A collection length cannot fit its native u32 count field.
    #[error("{field} count {count} exceeds native u32 width")]
    CountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Collection length before narrowing.
        count: usize,
    },
    /// Conditional content disagrees with its native selector.
    #[error("conditional calendar field `{field}` disagrees with selector")]
    ConditionalFieldMismatch {
        /// Conditional field name.
        field: &'static str,
    },
    /// A C string exceeds the evidenced native destination capacity.
    #[error("calendar string `{field}` has {actual} payload bytes; maximum is {maximum}")]
    StringTooLong {
        /// String field name.
        field: &'static str,
        /// Maximum payload bytes excluding the required NUL.
        maximum: usize,
        /// Actual payload bytes excluding the required NUL.
        actual: usize,
    },
}
