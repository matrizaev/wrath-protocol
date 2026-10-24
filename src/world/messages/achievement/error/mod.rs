//! Typed failures for achievement message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding an achievement message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AchievementError {
    /// Bounded body reader failure, including truncation and trailing bytes.
    #[error("achievement body read failed: {0}")]
    Read(#[from] ReadError),
    /// Checked output writer failure.
    #[error("achievement body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire primitive failure, including packed-GUID failures.
    #[error("achievement wire primitive failed: {0}")]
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
    #[error("achievement body size overflowed for `{field}`")]
    LengthOverflow {
        /// Field or operation whose size calculation overflowed.
        field: &'static str,
    },
    /// A stream record ID uses a negative signed sentinel value.
    #[error("{field} ID {value:#010x} is reserved as a stream terminator")]
    InvalidRecordId {
        /// Record-ID namespace.
        field: &'static str,
        /// Raw u32 identifier.
        value: u32,
    },
    /// A stream terminator does not have its sign bit set.
    #[error("achievement stream terminator {value:#010x} is not negative")]
    InvalidStreamTerminator {
        /// Raw signed terminator word.
        value: u32,
    },
    /// Native server-first handler buffer cannot hold the NUL-terminated name.
    #[error("server-first name has {actual} bytes; maximum is {maximum}")]
    NameTooLong {
        /// Name bytes, excluding NUL.
        actual: usize,
        /// Maximum accepted name bytes, excluding NUL.
        maximum: usize,
    },
}
