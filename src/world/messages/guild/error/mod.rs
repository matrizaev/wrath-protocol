use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a reviewed guild message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum GuildError {
    /// Input truncation, missing bounded string terminator, or forbidden trailing bytes.
    #[error("guild body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked size arithmetic failed.
    #[error("guild body write failed: {0}")]
    Write(#[from] WriteError),
    /// A shared wire primitive rejected a value or could not allocate it.
    #[error("guild wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A collection allocation failed after wire feasibility checks.
    #[error("guild message allocation failed")]
    Allocation {
        /// Preserved allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A reviewed native bound or wire-field width was exceeded.
    #[error("guild {field} value {actual} exceeds maximum {maximum}")]
    OutOfRange {
        /// Field whose native bound was exceeded.
        field: &'static str,
        /// Observed content width or element count.
        actual: usize,
        /// Maximum content width or element count.
        maximum: usize,
    },
    /// A selector-dependent field presence does not match its native branch.
    #[error("guild {field} presence does not match selector {selector}")]
    ConditionalField {
        /// Field whose conditional presence was inconsistent.
        field: &'static str,
        /// Raw selector controlling its layout.
        selector: u8,
    },
    /// A selector has no native branch for this raw value.
    #[error("guild {field} selector {value} has no native branch")]
    InvalidSelector {
        /// Selector field with no matching branch.
        field: &'static str,
        /// Exact selector byte.
        value: u8,
    },
    /// A wire boolean is not encoded as canonical zero or one.
    #[error("guild {field} boolean byte {value} is not zero or one")]
    InvalidBoolean {
        /// Boolean field with an invalid wire byte.
        field: &'static str,
        /// Exact invalid byte.
        value: u8,
    },
    /// Checked count, offset, or body-size arithmetic overflowed.
    #[error("guild length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
