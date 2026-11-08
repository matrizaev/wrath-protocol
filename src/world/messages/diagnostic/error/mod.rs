use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding an admitted diagnostic message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DiagnosticError {
    /// Truncated input or forbidden trailing bytes.
    #[error("diagnostic body read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared wire primitive failed.
    #[error("diagnostic wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Output allocation or checked-size failure; no partial output escapes.
    #[error("diagnostic body write failed: {0}")]
    Write(#[from] WriteError),
    /// A source-bounded field exceeds its native destination capacity.
    #[error("diagnostic field {field} has {actual} wire bytes; maximum is {maximum}")]
    FieldTooLong {
        /// Field whose native capacity was exceeded.
        field: &'static str,
        /// Actual field size including any wire terminator.
        actual: usize,
        /// Maximum field size including any wire terminator.
        maximum: usize,
    },
}
