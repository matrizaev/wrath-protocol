//! Typed failures for combat-log message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a combat-log body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CombatLogError {
    /// Truncated input or forbidden trailing bytes.
    #[error("combat-log body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("combat-log body write failed: {0}")]
    Write(#[from] WriteError),
    /// Packed GUID or other shared primitive failure.
    #[error("combat-log primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A selector and its conditional field presence disagree.
    #[error(
        "combat-log field {field} presence does not match selector {selector:#x}: expected {expected}, present {present}"
    )]
    ConditionalFieldMismatch {
        /// Conditional field name.
        field: &'static str,
        /// Exact raw selector value.
        selector: u32,
        /// Whether the selector requires the field.
        expected: bool,
        /// Whether the supplied representation contains the field.
        present: bool,
    },
    /// Checked body-size arithmetic overflowed.
    #[error("combat-log body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
