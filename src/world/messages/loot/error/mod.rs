//! Typed failures for loot message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a loot message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LootError {
    /// Truncated input or forbidden trailing bytes.
    #[error("loot body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("loot body write failed: {0}")]
    Write(#[from] WriteError),
    /// Full-GUID or other shared primitive failure.
    #[error("loot primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Allocation failed after the wire count and byte region were validated.
    #[error("loot message allocation failed: {source}")]
    Allocation {
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A wire-derived loot record count exceeds its native u8 field.
    #[error("loot record count {count} exceeds u8 maximum {maximum}")]
    CountTooLarge {
        /// Requested item count.
        count: usize,
        /// Maximum representable item count.
        maximum: u8,
    },
    /// Raw loot method and selected response body disagree.
    #[error("loot method {loot_method:#04x} disagrees with error-body selection {has_error_body}")]
    ResponseShape {
        /// Raw loot method selector.
        loot_method: u8,
        /// Whether error-only body was supplied.
        has_error_body: bool,
    },
    /// Encoded loot body length arithmetic overflowed.
    #[error("loot body length overflow for {field}")]
    LengthOverflow {
        /// Length component being calculated.
        field: &'static str,
    },
}
