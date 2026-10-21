//! Typed failures for trade message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a trade message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TradeError {
    /// Truncated input or forbidden trailing bytes.
    #[error("trade body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("trade body write failed: {0}")]
    Write(#[from] WriteError),
    /// Allocation failed after the record region was validated.
    #[error("trade message allocation failed")]
    Allocation {
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A status selector has no reviewed build-12340 body layout.
    #[error("unsupported trade status selector {actual:#010x}")]
    UnsupportedStatus {
        /// Full raw selector value.
        actual: u32,
    },
    /// Extended-update remainder is not a whole number of fixed-width records.
    #[error("trade update has {remaining} record bytes; record width is {record_width}")]
    PartialItemRecord {
        /// Remaining bytes after the fixed prefix and complete records.
        remaining: usize,
        /// Native record width in bytes.
        record_width: usize,
    },
    /// Encoded record count or output length arithmetic overflowed.
    #[error("trade body length overflow for {field}")]
    LengthOverflow {
        /// Length component being calculated.
        field: &'static str,
    },
}
