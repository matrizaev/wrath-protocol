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
    /// A native bounded string or count exceeded its reviewed build-12340 maximum.
    #[error("guild {field} value {actual} exceeds native maximum {maximum}")]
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
    /// Checked count, offset, or body-size arithmetic overflowed.
    #[error("guild length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
