//! Typed failures for spellbook message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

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
    /// A decoded vector could not reserve its bounded wire count.
    #[error("could not reserve spellbook {field} records")]
    Allocation {
        /// Record collection which failed to reserve.
        field: &'static str,
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// A message collection exceeds its u16 wire count.
    #[error("spellbook {field} count {count} exceeds u16")]
    CountOverflow {
        /// Counted record collection.
        field: &'static str,
        /// Actual in-memory element count.
        count: usize,
    },
    /// Checked body-size arithmetic overflowed.
    #[error("spellbook body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
