//! Typed failures for gossip message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a gossip message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GossipError {
    /// Truncated input or forbidden trailing bytes.
    #[error("gossip body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("gossip body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared GUID, string, float, or vector primitive failure.
    #[error("gossip primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Allocation failed after the counted input was validated.
    #[error("gossip collection allocation failed: {source}")]
    Allocation {
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A collection count exceeds the native-supported maximum for its field.
    #[error("gossip field {field} count {count} exceeds maximum {maximum}")]
    CountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Requested element count.
        count: usize,
        /// Maximum supported count for this field.
        maximum: u32,
    },
    /// String content exceeds the native client's destination capacity.
    #[error("gossip field {field} string length {length} exceeds maximum {maximum}")]
    StringTooLong {
        /// String field name.
        field: &'static str,
        /// Content length excluding the wire terminator.
        length: usize,
        /// Maximum content length excluding the wire terminator.
        maximum: usize,
    },
    /// Declared count cannot fit even the minimum bytes per record.
    #[error(
        "gossip field {field} count {count} needs at least {needed} bytes, only {remaining} remain"
    )]
    CountInfeasible {
        /// Counted field name.
        field: &'static str,
        /// Declared element count.
        count: usize,
        /// Minimum required bytes, including any required suffix.
        needed: usize,
        /// Remaining input bytes.
        remaining: usize,
    },
    /// Encoded body length arithmetic overflowed.
    #[error("gossip body length overflow for {field}")]
    LengthOverflow {
        /// Length component being calculated.
        field: &'static str,
    },
}
