//! Typed failures for vendor transaction and inventory-list bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a vendor message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VendorError {
    /// Truncated input or forbidden trailing bytes.
    #[error("vendor body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("vendor body write failed: {0}")]
    Write(#[from] WriteError),
    /// Full-GUID or other shared primitive failure.
    #[error("vendor primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Allocation failed after the wire list was validated.
    #[error("vendor list allocation failed: {source}")]
    Allocation {
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// The encoded item-list count exceeds its native u8 field.
    #[error("vendor item count {count} exceeds u8 maximum {maximum}")]
    CountTooLarge {
        /// Requested item count.
        count: usize,
        /// Maximum representable item count.
        maximum: u8,
    },
    /// Empty inventory requires an error octet; nonempty inventory forbids it.
    #[error("vendor empty-result octet presence {present} is invalid for {item_count} items")]
    EmptyResultPresence {
        /// Number of item records.
        item_count: usize,
        /// Whether empty-result octet is present.
        present: bool,
    },
    /// A one-byte boolean contains a value other than zero or one.
    #[error("vendor field {field} has invalid boolean octet {value:#04x}")]
    InvalidBoolean {
        /// Boolean field name.
        field: &'static str,
        /// Raw octet from the body.
        value: u8,
    },
    /// Encoded list length arithmetic overflowed.
    #[error("vendor body length overflow for {field}")]
    LengthOverflow {
        /// Length component being calculated.
        field: &'static str,
    },
}
