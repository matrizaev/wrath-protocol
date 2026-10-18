//! Typed failures for provisional spell-state body codecs.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a provisional spell-state message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SpellStateError {
    /// Truncated input or forbidden trailing bytes.
    #[error("spell-state body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("spell-state body write failed: {0}")]
    Write(#[from] WriteError),
    /// Packed GUID or other shared primitive failure.
    #[error("spell-state primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A selector and its conditional field presence disagree.
    #[error(
        "spell-state field {field} presence does not match selector {selector:#x}: expected {expected}, present {present}"
    )]
    ConditionalFieldMismatch {
        /// Conditional field name.
        field: &'static str,
        /// Exact raw mask value.
        selector: u32,
        /// Whether the selector requires the field.
        expected: bool,
        /// Whether the supplied representation contains the field.
        present: bool,
    },
    /// Spell ID zero denotes removal and cannot have active aura fields.
    #[error("active aura update cannot use zero spell ID")]
    ZeroActiveAuraSpell,
    /// A bounded decoder could not reserve a remainder-derived vector.
    #[error("could not reserve spell-state field {field}")]
    Allocation {
        /// Counted field name.
        field: &'static str,
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked encoded-size or reader-offset arithmetic overflowed.
    #[error("spell-state length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
