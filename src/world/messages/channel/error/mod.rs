use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a channel or voice message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ChannelError {
    /// Truncated input or forbidden trailing bytes.
    #[error("channel body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("channel body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire-primitive construction or size failure.
    #[error("channel wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A native channel-notification selector disagrees with supplied variant.
    #[error("channel notification selector {selector:#04X} does not select supplied variant")]
    InvalidNotificationVariant {
        /// Raw notification selector.
        selector: u8,
    },
    /// A voice roster count exceeds the native fixed remote-member array.
    #[error("voice roster count {count} exceeds native maximum {maximum}")]
    VoiceRosterCountTooLarge {
        /// Raw member count, including local player.
        count: u8,
        /// Maximum safe count, including local player.
        maximum: u8,
    },
    /// A voice roster count and its remote-member vector disagree.
    #[error("voice roster count {count} requires {expected} remote members, got {actual}")]
    VoiceRosterMemberCountMismatch {
        /// Raw count, including local player.
        count: u8,
        /// Remote-member count selected by the native `count - 1` operation, floored at zero.
        expected: usize,
        /// Number of records supplied or decoded.
        actual: usize,
    },
    /// A counted record list cannot fit in bytes remaining in its body.
    #[error("{field} count {count} needs {required_bytes} bytes, only {remaining} remain")]
    CountExceedsRemaining {
        /// Counted field name.
        field: &'static str,
        /// Raw count from the body.
        count: u32,
        /// Checked byte width required for all records.
        required_bytes: usize,
        /// Available bytes in the enclosing body.
        remaining: usize,
    },
    /// A NUL-terminated string exceeds native reader capacity.
    #[error("{field} uses {actual} wire bytes; native maximum is {maximum}")]
    NativeCStringTooLong {
        /// Field identified by the native bounded reader.
        field: &'static str,
        /// Encoded string length, including final NUL.
        actual: usize,
        /// Maximum encoded length, including final NUL.
        maximum: usize,
    },
    /// A counted member vector does not fit its u32 wire count.
    #[error("{field} contains {count} entries, which cannot fit its u32 count")]
    CountOutOfRange {
        /// Counted field name.
        field: &'static str,
        /// Number of entries in owned vector.
        count: usize,
    },
    /// A checked channel-body size calculation overflowed.
    #[error("channel body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// Reserving a count-selected member list failed.
    #[error("could not reserve {count} entries for {field}: {source}")]
    CollectionAllocation {
        /// Collection identified by its wire field.
        field: &'static str,
        /// Number of entries requested after count-feasibility validation.
        count: usize,
        /// Preserved allocator failure.
        #[source]
        source: TryReserveError,
    },
}
