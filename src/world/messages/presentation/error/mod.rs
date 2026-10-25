//! Typed failures for presentation message bodies.

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a presentation message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PresentationError {
    /// Truncated input or forbidden trailing bytes.
    #[error("presentation body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("presentation body write failed: {0}")]
    Write(#[from] WriteError),
    /// Failure from a shared lossless wire primitive.
    #[error("presentation wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A native-width count cannot represent the supplied collection length.
    #[error("{field} count {actual} exceeds wire maximum {maximum}")]
    CountOverflow {
        /// Counted field whose wire width was exceeded.
        field: &'static str,
        /// Supplied collection length.
        actual: usize,
        /// Maximum count representable by the field.
        maximum: u64,
    },
    /// A known result selector was supplied through the unknown-result variant.
    #[error("known difficulty result selector {selector} cannot use the unknown variant")]
    KnownDifficultyResultAsUnknown {
        /// Native result selector that already has a dedicated variant.
        selector: u32,
    },
}
