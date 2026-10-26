use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::envelope::EnvelopeError;

/// Failure decoding, validating, sizing, or encoding a build-12340 game-master body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GameMasterError {
    /// Truncated input or forbidden trailing bytes in a nested record.
    #[error("game-master body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size calculation failed.
    #[error("game-master body write failed: {0}")]
    Write(#[from] WriteError),
    /// Construction of a raw NUL-terminated ticket or chat-log string failed.
    #[error("game-master string failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// One zlib stream failed validation or exceeded caller output limit.
    #[error("game-master compression failed: {0}")]
    Envelope(#[from] EnvelopeError),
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
    /// A received ticket status selects text, but no text fields were supplied.
    #[error("ticket status {status} requires its text payload")]
    TicketStatusRequiresText {
        /// Raw ticket status word.
        status: u32,
    },
    /// A ticket or response `CString` exceeds its native receiver capacity.
    #[error("game-master string {field} has {length} content bytes; maximum is {maximum}")]
    StringTooLong {
        /// Name of the bounded string field.
        field: &'static str,
        /// Content bytes excluding NUL.
        length: usize,
        /// Maximum content bytes excluding NUL.
        maximum: usize,
    },
    /// Survey answer used zero question ID, which is the stream sentinel.
    #[error("survey answer question ID must be nonzero")]
    ZeroSurveyQuestionId,
    /// Survey answer count exceeds the native ten-record loop bound.
    #[error("survey has {count} answers; native maximum is {maximum}")]
    TooManySurveyAnswers {
        /// Supplied answer count.
        count: usize,
        /// Native maximum answer count.
        maximum: usize,
    },
    /// A counted `CString` has no room for its required NUL terminator.
    #[error("game-master sized string {field} has invalid wire length {length}")]
    InvalidSizedStringLength {
        /// Counted field name.
        field: &'static str,
        /// Raw count including the required terminator.
        length: u32,
    },
    /// A counted `CString`'s final byte is not its required NUL terminator.
    #[error("game-master sized string {field} is missing its final NUL")]
    InvalidSizedStringTerminator {
        /// Counted field name.
        field: &'static str,
    },
    /// Could not reserve a bounded collection while decoding.
    #[error("could not reserve game-master storage for {field}")]
    Allocation {
        /// Collection being decoded.
        field: &'static str,
        /// Standard-library allocation failure.
        #[source]
        source: TryReserveError,
    },
}
