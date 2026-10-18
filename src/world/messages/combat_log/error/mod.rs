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
    /// A payload representation does not match its raw selector.
    #[error("combat-log payload for selector {effect:#x} does not match {payload}")]
    EffectPayloadMismatch {
        /// Raw selector value.
        effect: u32,
        /// Expected payload representation.
        payload: &'static str,
    },
    /// A byte string supplied to a NUL-terminated field contains an embedded NUL.
    #[error("combat-log field {field} contains an embedded NUL byte")]
    EmbeddedNul {
        /// Field name.
        field: &'static str,
    },
    /// A capped native string has a non-NUL terminator before its content cap.
    #[error("combat-log field {field} has a non-NUL terminator before the content cap")]
    InvalidStringTerminator {
        /// String field name.
        field: &'static str,
    },
    /// A bounded native string exceeds its maximum wire width.
    #[error("combat-log field {field} has length {actual}, maximum is {maximum}")]
    LengthLimit {
        /// Field name.
        field: &'static str,
        /// Observed length.
        actual: usize,
        /// Maximum allowed length.
        maximum: usize,
    },
    /// A native-required remainder field was empty.
    #[error("combat-log body field {field} must contain at least one value")]
    EmptyField {
        /// Required field name.
        field: &'static str,
    },
    /// Checked body-size arithmetic overflowed.
    #[error("combat-log body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// The signed batch count does not match supplied nested records.
    #[error("combat-log batch count {declared} does not match {actual} records")]
    RecordCountMismatch {
        /// Raw signed count in the batch header.
        declared: i32,
        /// Number of supplied nested records.
        actual: usize,
    },
    /// A recognized nested opcode cannot be represented as an opaque record.
    #[error("combat-log batch opcode {opcode:#06x} requires its typed payload")]
    MissingNestedPayload {
        /// Raw nested opcode.
        opcode: u32,
    },
}
