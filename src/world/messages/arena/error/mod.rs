use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a reviewed arena-team or commentator body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ArenaError {
    /// Input truncation, missing terminator, or forbidden trailing bytes.
    #[error("arena body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked size arithmetic failed.
    #[error("arena body write failed: {0}")]
    Write(#[from] WriteError),
    /// A shared protocol primitive rejected a value or failed allocation.
    #[error("arena wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A collection allocation failed after wire feasibility checks.
    #[error("arena message allocation failed")]
    Allocation {
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A conditional field does not match its raw selector.
    #[error("arena field {field} presence does not match selector {selector}")]
    ConditionalField {
        /// Field whose presence disagrees with selector.
        field: &'static str,
        /// Raw controlling selector.
        selector: u32,
    },
    /// A collection count does not fit its wire width.
    #[error("arena count {field} value {actual} exceeds maximum {maximum}")]
    CountOutOfRange {
        /// Count field name.
        field: &'static str,
        /// Requested element count.
        actual: usize,
        /// Maximum representable element count.
        maximum: usize,
    },
    /// A decoded signed count and element vector disagree.
    #[error("arena count {field} value {count} does not match {actual} entries")]
    CountMismatch {
        /// Count field name.
        field: &'static str,
        /// Preserved signed wire count.
        count: i32,
        /// Supplied number of entries.
        actual: usize,
    },
    /// A C string exceeds the native receiver's bounded destination capacity.
    #[error("arena string {field} has {actual} content bytes; maximum is {maximum}")]
    StringTooLong {
        /// String field name.
        field: &'static str,
        /// Actual content bytes, excluding NUL.
        actual: usize,
        /// Maximum content bytes, excluding NUL.
        maximum: usize,
    },
    /// Checked count or body-size arithmetic overflowed.
    #[error("arena length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
