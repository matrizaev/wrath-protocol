//! Typed failures for group and raid message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a group or raid message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GroupError {
    /// Truncated input or forbidden trailing bytes.
    #[error("group body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("group body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire-string or primitive construction failure.
    #[error("group wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Invite dungeon list cannot be represented by its one-byte count.
    #[error("group invite dungeon count {actual} exceeds wire maximum {maximum}")]
    InvalidDungeonCount {
        /// Number of values supplied by the caller.
        actual: usize,
        /// Largest count representable by the wire field.
        maximum: u8,
    },
    /// Raid-target set index uses request-icons sentinel, which has no GUID field.
    #[error("raid target index {value:#04x} is reserved for icon-list requests")]
    InvalidRaidTargetIndex {
        /// Reserved request-icons sentinel.
        value: u8,
    },
    /// Saved-instance record count exceeds its native four-byte count field.
    #[error("raid-instance record count {actual} exceeds the u32 wire maximum")]
    InvalidRaidInstanceCount {
        /// Number of records supplied by the caller.
        actual: usize,
    },
    /// Roster member count exceeds its native four-byte count field.
    #[error("group-list member count {actual} exceeds the u32 wire maximum")]
    InvalidGroupMemberCount {
        /// Number of members supplied by the caller.
        actual: usize,
    },
    /// A selected known update-mask field is missing or an unselected field is supplied.
    #[error("party update-mask field {field} does not match selected mask bits")]
    MaskFieldMismatch {
        /// Name of field whose presence disagrees with the mask.
        field: &'static str,
    },
    /// Aura mask population differs from supplied aura records.
    #[error("party aura mask selects {expected} records but body contains {actual}")]
    AuraCountMismatch {
        /// Number of aura records represented by mask bits.
        expected: usize,
        /// Number of supplied aura records.
        actual: usize,
    },
    /// Conditional fields do not match their native selector branch.
    #[error("conditional group field {field} does not match selector {selector:#010x}")]
    ConditionalFieldMismatch {
        /// Conditional field or field group.
        field: &'static str,
        /// Raw selector or derived wire count controlling field presence.
        selector: u32,
    },
    /// Native encounter-frame dispatch has no reviewed payload contract for this tag.
    #[error("unsupported native encounter-frame selector {value}")]
    UnsupportedEncounterFrame {
        /// Unrecognized raw selector.
        value: u32,
    },
}
