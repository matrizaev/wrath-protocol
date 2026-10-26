use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding, validating, sizing, or encoding a refer-a-friend body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ReferralError {
    /// Body input was truncated or had trailing bytes.
    #[error("referral body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked size calculation failed.
    #[error("referral body write failed: {0}")]
    Write(#[from] WriteError),
    /// A shared GUID or string primitive failed.
    #[error("referral wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Failure result is outside the supported build-12340 code catalog.
    #[error("unsupported refer-a-friend failure code {value:#010X}")]
    UnsupportedFailureCode {
        /// Full raw little-endian `u32` from the body.
        value: u32,
    },
    /// Result selector and optional target name did not match.
    #[error(
        "refer-a-friend result {result:?} requires target-name presence {required}, got {present}"
    )]
    TargetNamePresenceMismatch {
        /// Validated result selector.
        result: super::failure::ReferAFriendFailureCode,
        /// Required name presence for this result.
        required: bool,
        /// Supplied name presence.
        present: bool,
    },
}
