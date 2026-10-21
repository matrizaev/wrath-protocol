//! Typed failures for quest message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a quest message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum QuestError {
    /// Truncated input or forbidden trailing bytes.
    #[error("quest body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("quest body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared GUID, string, float, or vector primitive failure.
    #[error("quest primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Allocation failed after the relevant wire region was validated.
    #[error("quest collection allocation failed: {source}")]
    Allocation {
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A collection count does not fit its native count field.
    #[error("quest field {field} count {count} exceeds maximum {maximum}")]
    CountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Requested element count.
        count: usize,
        /// Maximum count representable by the wire field.
        maximum: u32,
    },
    /// Raw count does not match the records selected by native count semantics.
    #[error("quest field {field} raw count {count} does not match {actual} records")]
    CountContentMismatch {
        /// Counted field name.
        field: &'static str,
        /// Preserved raw count word.
        count: u32,
        /// Number of represented records.
        actual: usize,
    },
    /// A one-byte boolean contains a value other than zero or one.
    #[error("quest field {field} has invalid boolean octet {value:#04x}")]
    InvalidBoolean {
        /// Boolean field name.
        field: &'static str,
        /// Rejected raw octet.
        value: u8,
    },
    /// Declared count cannot fit even the minimum bytes per record.
    #[error(
        "quest field {field} count {count} needs at least {needed} bytes, only {remaining} remain"
    )]
    CountInfeasible {
        /// Counted field name.
        field: &'static str,
        /// Declared element count.
        count: usize,
        /// Minimum required bytes.
        needed: usize,
        /// Remaining input bytes.
        remaining: usize,
    },
    /// A NUL-terminated field exceeds a native fixed-buffer limit.
    #[error("quest field {field} has {length} content bytes; native maximum is {maximum}")]
    StringTooLong {
        /// Bounded string field name.
        field: &'static str,
        /// Observed content length, or minimum over-limit length when NUL is outside native buffer.
        length: usize,
        /// Maximum content length accepted by the native fixed buffer.
        maximum: usize,
    },
    /// Encoded quest body length arithmetic overflowed.
    #[error("quest body length overflow for {field}")]
    LengthOverflow {
        /// Length component being calculated.
        field: &'static str,
    },
}
