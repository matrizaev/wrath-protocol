//! Typed failures for spell body codecs.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::movement::info::MovementInfoError;

/// Failure decoding or encoding a provisional spell-message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SpellCastError {
    /// Truncated input or forbidden trailing bytes.
    #[error("spell body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("spell body write failed: {0}")]
    Write(#[from] WriteError),
    /// Packed GUID or other shared wire-primitive failure.
    #[error("spell body primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A selected raw value requires a body layout not represented here.
    #[error("unsupported spell body layout for {field}: {value:#x}")]
    UnsupportedLayout {
        /// Selector whose value selects an unsupported layout.
        field: &'static str,
        /// Exact raw selector value.
        value: u32,
    },
    /// A selector and its conditional field presence disagree.
    #[error(
        "spell field {field} presence does not match selector {selector:#x}: expected {expected}, present {present}"
    )]
    ConditionalFieldMismatch {
        /// Conditional field name.
        field: &'static str,
        /// Raw mask or selector value.
        selector: u32,
        /// Whether the wire selector requires the field.
        expected: bool,
        /// Whether the supplied representation contains the field.
        present: bool,
    },
    /// Rune cooldown byte count disagrees with transitioned rune bits.
    #[error("rune cooldown count mismatch: expected {expected}, got {actual}")]
    RuneCooldownCountMismatch {
        /// Count selected by initial/after masks.
        expected: usize,
        /// Supplied or decoded cooldown count.
        actual: usize,
    },
    /// A vector count cannot fit its native u8 count prefix.
    #[error("spell field {field} count {count} exceeds u8 maximum")]
    CountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Actual element count.
        count: usize,
    },
    /// A bounded decoder could not reserve a count-derived vector.
    #[error("could not reserve spell field {field}")]
    Allocation {
        /// Counted field name.
        field: &'static str,
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Shared movement record decoding or encoding failed.
    #[error("spell movement info failed: {0}")]
    MovementInfo(#[from] MovementInfoError),
    /// Checked encoded-size arithmetic overflowed.
    #[error("spell body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
