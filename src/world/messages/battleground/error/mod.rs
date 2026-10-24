//! Typed failures for battleground and `PvP` message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a battleground/PvP body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BattlegroundError {
    /// Truncation or forbidden trailing bytes.
    #[error("battleground body read failed: {0}")]
    Read(#[from] ReadError),
    /// Checked output allocation or size failure.
    #[error("battleground body write failed: {0}")]
    Write(#[from] WriteError),
    /// A validated shared wire primitive could not be read or written.
    #[error("battleground primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Complete body length is outside the exact admitted shape.
    #[error("invalid body length {actual} for `{field}`; expected {expected}")]
    BodyLength {
        /// Message or field name.
        field: &'static str,
        /// Actual body length.
        actual: usize,
        /// Human-readable admitted length shape.
        expected: &'static str,
    },
    /// Allocation failed after count feasibility was established.
    #[error("allocation failed for `{field}`: {source}")]
    Allocation {
        /// Counted field that needed storage.
        field: &'static str,
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A wire count cannot fit the platform's `usize`.
    #[error("wire count {count} for `{field}` exceeds platform capacity")]
    CountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Raw wire count.
        count: u32,
    },
    /// A count exceeds native fixed receiver storage.
    #[error("wire count {count} for `{field}` exceeds native capacity {maximum}")]
    CountLimitExceeded {
        /// Counted field name.
        field: &'static str,
        /// Raw wire count.
        count: u32,
        /// Native storage capacity.
        maximum: u32,
    },
    /// Counted fixed-width elements and any required suffix cannot fit in the enclosing body.
    #[error("count {count} for `{field}` needs {required} bytes, {available} remain")]
    CountInfeasible {
        /// Counted field name.
        field: &'static str,
        /// Raw wire count.
        count: u32,
        /// Checked minimum byte requirement, including any required suffix.
        required: usize,
        /// Bytes available in the enclosing body.
        available: usize,
    },
    /// A raw selector and its conditional fields disagree.
    #[error("selector {selector} disagrees with conditional `{field}` presence")]
    ConditionalMismatch {
        /// Raw layout selector.
        selector: u32,
        /// Conditional field name.
        field: &'static str,
    },
    /// A C string exceeds a native fixed-width destination.
    #[error("wire string `{field}` exceeds native capacity {maximum} bytes including NUL")]
    StringTooLong {
        /// String field name.
        field: &'static str,
        /// Maximum encoded width including terminator.
        maximum: usize,
    },
    /// Message's coupled selectors and record variants disagree.
    #[error("record variant does not match selector {selector} for `{field}`")]
    VariantMismatch {
        /// Raw selector value.
        selector: u32,
        /// Selected record family.
        field: &'static str,
    },
    /// A count or aggregate encoded size overflowed.
    #[error("encoded size overflow for `{field}`")]
    LengthOverflow {
        /// Operation whose size overflowed.
        field: &'static str,
    },
}
