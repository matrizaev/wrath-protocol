//! Typed failures for client-settings and account-data bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::envelope::EnvelopeError;

/// Failure decoding or encoding a client-settings message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientSettingsError {
    /// Input was truncated or contained bytes after a complete fixed body.
    #[error("client-settings body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked size calculation failed.
    #[error("client-settings body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire primitive failed.
    #[error("client-settings primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Account-data zlib composition failed.
    #[error("account-data compression failed: {0}")]
    Envelope(#[from] EnvelopeError),
    /// Declared expansion exceeds caller-selected limit; limit is not a wire cap.
    #[error("declared decompressed size {declared} exceeds caller limit {limit}")]
    OutputLimitExceeded {
        /// Native u32 expanded-size field.
        declared: u32,
        /// Caller-selected maximum expansion.
        limit: usize,
    },
    /// Zlib stream ended at a different size than its native declaration.
    #[error("account-data declares {declared} decompressed bytes but produced {actual}")]
    DecompressedSizeMismatch {
        /// Native u32 expanded-size field.
        declared: u32,
        /// Actual expanded size.
        actual: usize,
    },
    /// Allocation failed after timestamp-count feasibility checks.
    #[error("allocation failed for `{field}`: {source}")]
    Allocation {
        /// Counted field that required storage.
        field: &'static str,
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// Timestamp vector length does not match low-eight-bit cache mask.
    #[error("cache mask {mask:#010X} selects {expected} timestamps, got {actual}")]
    CacheTimestampCountMismatch {
        /// Raw u32 mask, including unknown upper bits.
        mask: u32,
        /// Number selected by the native low-eight-bit contract.
        expected: usize,
        /// Supplied timestamp count.
        actual: usize,
    },
    /// Decompressed byte length cannot fit the native u32 field.
    #[error("decompressed account-data size {size} does not fit u32")]
    DecompressedSizeTooLarge {
        /// Input length.
        size: usize,
    },
    /// Action-button array presence disagrees with native behavior selector.
    #[error(
        "action-button behavior {behavior} has button data presence {has_button_data}; arrays are present only for behaviors 0 and 1"
    )]
    ActionButtonsDataMismatch {
        /// Raw behavior selector.
        behavior: u8,
        /// Whether the 144-word array was supplied.
        has_button_data: bool,
    },
    /// Checked message-size arithmetic overflowed.
    #[error("client-settings size overflow for `{field}`")]
    LengthOverflow {
        /// Field or operation whose length arithmetic failed.
        field: &'static str,
    },
}
