use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a complete query body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum QueryError {
    /// Truncated input or forbidden trailing bytes.
    #[error("query body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output reservation or writing failed; no partial output escapes.
    #[error("query body write failed: {0}")]
    Write(#[from] WriteError),
    /// Counted query records could not be reserved after wire-feasibility checks.
    #[error("could not reserve query records")]
    Allocation {
        /// Standard-library reservation failure.
        #[source]
        source: TryReserveError,
    },
    /// Owned raw string could not be constructed.
    #[error("query string failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Marked page key cannot be used as an unmarked constructor argument.
    #[error("page key {page_id:#010x} carries missing marker")]
    InvalidPageKey {
        /// Invalid raw page key.
        page_id: u32,
    },
    /// Template/name response constructor received an already marked entry key.
    #[error("template key {entry:#010x} carries missing marker")]
    InvalidTemplateKey {
        /// Offending raw entry key.
        entry: u32,
    },
    /// A positive stat count requires corresponding records.
    #[error("positive item stat count {count} cannot describe an empty region")]
    PositiveEmptyStatCount {
        /// Rejected count.
        count: i32,
    },
    /// A multiple-item response has more records than its u8 count can encode.
    #[error("item-query multiple response has {count} records; maximum is 255")]
    TooManyMultipleItems {
        /// Rejected record count.
        count: usize,
    },
    /// Low inspect-mask bits must derive from selected slots.
    #[error("inspect high-bit argument {bits:#010x} contains low slot bits")]
    InspectLowMaskBits {
        /// Rejected mask argument.
        bits: u32,
    },
    /// Encoded query body cannot fit in usize.
    #[error("query body length overflow")]
    LengthOverflow,
}
