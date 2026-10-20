//! Typed chat-body codec failures.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a chat message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ChatError {
    /// Truncated input or forbidden trailing bytes.
    #[error("chat body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("chat body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire-string construction or size failure.
    #[error("chat wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Chat selector and conditional target presence disagree.
    #[error(
        "chat type {chat_type:#010X} target presence mismatch: expected {expected}, got {actual}"
    )]
    InvalidTargetPresence {
        /// Raw chat-type selector.
        chat_type: u32,
        /// Whether the selected wire layout requires a target.
        expected: bool,
        /// Whether a target value was supplied.
        actual: bool,
    },
    /// Raw chat type does not select the supplied route variant.
    #[error("raw chat type {chat_type:#04X} does not select supplied message route")]
    InvalidMessageRoute {
        /// Raw chat-type octet.
        chat_type: u8,
    },
    /// A conditional chat field is inconsistent with the raw type or GUID.
    #[error("chat conditional field {field} expected presence {expected}, got {actual}")]
    InvalidConditionalPresence {
        /// Conditional field name.
        field: &'static str,
        /// Whether native/source-selected layout requires the field.
        expected: bool,
        /// Whether the field is present in the value.
        actual: bool,
    },
    /// Text-emote name count cannot fit its native u32 field.
    #[error("text-emote name count {actual} cannot fit its u32 wire field")]
    NameLengthOutOfRange {
        /// Name byte count, including a selected NUL terminator when applicable.
        actual: usize,
    },
    /// Text-emote content-byte-count form lacked its following NUL byte.
    #[error("text-emote name terminator has invalid value {actual:#04X}")]
    InvalidNameTerminator {
        /// Actual byte after a content-byte-counted name.
        actual: u8,
    },
    /// Checked chat-body size arithmetic overflowed.
    #[error("chat body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// Raw signed spam-record count disagrees with owned records.
    #[error("spam-record count {raw_count:#010X} selects {expected} records, got {actual}")]
    SpamRecordCountMismatch {
        /// Unmodified count word from the body.
        raw_count: u32,
        /// Number of records selected by native signed-count behavior.
        expected: usize,
        /// Number of owned records supplied.
        actual: usize,
    },
    /// A spam-record `CString` exceeds the native reader's bounded capacity.
    #[error("spam record {index} uses {actual} wire bytes; maximum is {maximum}")]
    SpamRecordStringTooLong {
        /// Zero-based record position.
        index: usize,
        /// Encoded wire length, including final NUL.
        actual: usize,
        /// Maximum wire length accepted by the native string reader.
        maximum: usize,
    },
    /// Allocating the counted spam-record list failed.
    #[error("could not reserve {count} spam records: {source}")]
    SpamRecordAllocation {
        /// Number of records requested from the checked wire count.
        count: usize,
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
}
