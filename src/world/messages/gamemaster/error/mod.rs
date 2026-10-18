use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::ReadError;
use crate::types::PrimitiveError;
use crate::world::envelope::EnvelopeError;

/// Failure decoding a build-12340 game-master ticket body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GameMasterError {
    /// Truncated input or forbidden trailing bytes in a nested record.
    #[error("game-master ticket body read failed: {0}")]
    Read(#[from] ReadError),
    /// Construction of a raw NUL-terminated ticket or chat-log string failed.
    #[error("game-master ticket string failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// One zlib stream failed validation or exceeded caller output limit.
    #[error("game-master ticket compression failed: {0}")]
    Envelope(#[from] EnvelopeError),
    /// Counted ticket fields could not be reserved.
    #[error("could not reserve game-master ticket records")]
    Allocation {
        /// Standard-library allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// Native boolean octet is not zero or one.
    #[error("game-master ticket {field} has invalid boolean value {value}")]
    InvalidBoolean {
        /// Boolean field name.
        field: &'static str,
        /// Invalid wire octet.
        value: u8,
    },
    /// Timestamp count and expanded chat-log presence disagree.
    #[error(
        "game-master ticket has {timestamp_count} timestamps but declares expanded chat size {expanded_size}"
    )]
    ChatLogPresenceMismatch {
        /// Number of counted prior-chat rows.
        timestamp_count: usize,
        /// Declared expanded chat-log size, including its NUL when present.
        expanded_size: u32,
    },
    /// Counted prior-chat rows produced an empty chat-log `CString`.
    #[error("game-master ticket has {timestamp_count} timestamps but empty chat log")]
    EmptyChatLogWithTimestamps {
        /// Number of counted prior-chat rows.
        timestamp_count: usize,
    },
    /// Decompressed ticket data length disagrees with its wire declaration.
    #[error("game-master ticket data declares {declared} bytes, but expands to {actual}")]
    ExpandedSizeMismatch {
        /// Declared expanded length from the wire.
        declared: u32,
        /// Actual decompressed length.
        actual: usize,
    },
    /// Count/length arithmetic exceeded host addressable size.
    #[error("game-master ticket length overflow for {field}")]
    LengthOverflow {
        /// Counted field whose size could not be represented.
        field: &'static str,
    },
}
