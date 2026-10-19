//! Typed failures for spellbook message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a spellbook message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SpellbookError {
    /// Truncated input or forbidden trailing bytes.
    #[error("spellbook body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("spellbook body write failed: {0}")]
    Write(#[from] WriteError),
    /// Packed GUID read/write failure preserved from shared primitive codec.
    #[error(transparent)]
    Primitive(#[from] PrimitiveError),
    /// A decoded vector could not reserve its bounded wire count.
    #[error("could not reserve spellbook {field} records")]
    Allocation {
        /// Record collection which failed to reserve.
        field: &'static str,
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// A message collection exceeds its count field's wire maximum.
    #[error("spellbook {field} count {count} exceeds wire maximum {maximum}")]
    CountOverflow {
        /// Counted record collection.
        field: &'static str,
        /// Actual in-memory element count.
        count: usize,
        /// Maximum count representable by the field.
        maximum: usize,
    },
    /// Occupied slots disagree with selected bits in a raw mask.
    #[error("spellbook {field} mask {raw_mask:#010x} disagrees with slots {expected_mask:#010x}")]
    MaskMismatch {
        /// Masked structure whose occupied fields did not match.
        field: &'static str,
        /// Raw mask from the caller.
        raw_mask: u32,
        /// Mask derived from occupied slots.
        expected_mask: u32,
    },
    /// A raw selector disagrees with its conditional payload branch.
    #[error("spellbook {field} branch disagrees with selector {selector}")]
    VariantMismatch {
        /// Conditional payload whose branch did not match.
        field: &'static str,
        /// Raw selector value.
        selector: u8,
    },
    /// Checked body-size arithmetic overflowed.
    #[error("spellbook body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
