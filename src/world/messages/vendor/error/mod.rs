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
    /// The vendor item-list count exceeds native maximum 150.
    #[error("vendor item count {count} exceeds native maximum {maximum}")]
    CountTooLarge {
        /// Requested item count.
        count: usize,
        /// Maximum native item count.
        maximum: u8,
    },
    /// The item-record branch of the vendor list must contain at least one record.
    #[error("vendor item-record branch must contain at least one item")]
    EmptyItemRecords,
    /// Encoded list length arithmetic overflowed.
    #[error("vendor body length overflow for {field}")]
    LengthOverflow {
        /// Length component being calculated.
        field: &'static str,
    },
    /// A counted variable-length message exceeds its native u32 count field.
    #[error("vendor {field} count {count} exceeds u32 maximum {maximum}")]
    CountTooLargeU32 {
        /// Counted message component.
        field: &'static str,
        /// Requested count.
        count: usize,
        /// Maximum representable count.
        maximum: u32,
    },
}
