//! Typed failures for pet-message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a pet message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PetError {
    /// Input was truncated or contained bytes after a complete body.
    #[error("pet message body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked size calculation failed.
    #[error("pet message body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire-string primitive failed.
    #[error("pet message string primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// One-byte boolean was neither zero nor one.
    #[error("pet message boolean `{field}` has invalid value {value:#04X}")]
    InvalidBoolean {
        /// Field carrying the invalid boolean octet.
        field: &'static str,
        /// Raw octet from the body.
        value: u8,
    },
    /// A stable-list row would address beyond native `CGStableInfo::m_pets`.
    #[error(
        "stable-list record {record_index} exceeds native pet storage after {stabled_records} stabled records"
    )]
    NativeStableListCapacity {
        /// Zero-based row that would address outside the six-entry native array.
        record_index: usize,
        /// Earlier rows whose state octet has bit `0x02` set.
        stabled_records: usize,
    },
    /// Active pet-spell data cannot use the native zero-GUID removal selector.
    #[error("pet spell action-bar data requires a nonzero pet GUID")]
    ZeroPetGuidWithActionBars,
    /// Feedback spell-ID presence did not match the native feedback selector.
    #[error("pet feedback {feedback} requires spell-ID presence {required}, got {present}")]
    InvalidFeedbackSpellIdPresence {
        /// Raw feedback octet.
        feedback: u8,
        /// Whether feedback 2 or 3 requires a spell ID.
        required: bool,
        /// Whether the caller supplied a spell ID.
        present: bool,
    },
}
