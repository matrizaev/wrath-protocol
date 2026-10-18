//! Typed failures for inventory message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding an inventory message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum InventoryError {
    /// Truncated input or forbidden trailing bytes.
    #[error("inventory body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("inventory body write failed: {0}")]
    Write(#[from] WriteError),
    /// Full-GUID or other shared primitive failure.
    #[error("inventory primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Selector and conditional fields disagree.
    #[error(
        "inventory field {field} presence does not match selector {selector:#04x}: expected {expected}, present {present}"
    )]
    ConditionalFieldMismatch {
        /// Conditional field or branch name.
        field: &'static str,
        /// Raw result selector.
        selector: u8,
        /// Whether the selector requires the field.
        expected: bool,
        /// Whether the supplied representation contains the field.
        present: bool,
    },
}
