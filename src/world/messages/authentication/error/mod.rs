use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::envelope::EnvelopeError;

/// Failure while decoding or preparing world authentication and addon messages.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AuthenticationError {
    /// Shared checked-reader failure.
    #[error("world authentication read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("world authentication write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared raw wire-string construction failed.
    #[error("world authentication wire string failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// World-envelope compression composition failed.
    #[error("world authentication addon compression failed: {0}")]
    Envelope(#[from] EnvelopeError),
    /// Auth-session build does not match the fixed supported build.
    #[error("auth-session build {actual} does not match supported build 12340")]
    UnsupportedBuild {
        /// Build value retained from the wire or attempted construction.
        actual: u32,
    },
    /// An auth-response body shape is not defined for its raw result value.
    #[error("auth-response result {result:#04x} cannot carry the {shape} layout")]
    InvalidAuthResponseShape {
        /// Raw result selector.
        result: u8,
        /// Named body shape supplied to the constructor.
        shape: &'static str,
    },
    /// A conditional addon selector and its associated data disagree.
    #[error("addon selector {selector:#04x} disagrees with the presence of {field}")]
    AddonSelectorMismatch {
        /// Raw selector value.
        selector: u8,
        /// Conditional data field.
        field: &'static str,
    },
    /// A contextual addon count cannot fit the minimum records and final count word.
    #[error(
        "contextual addon count {expected_addon_count} cannot fit {available} bytes at {minimum_record_bytes} bytes per minimum record"
    )]
    ContextualAddonCountInfeasible {
        /// Caller-supplied addon count; this count is not present on the wire.
        expected_addon_count: usize,
        /// Bytes available for addon records after reserving the banned-count word.
        available: usize,
        /// Minimum bytes required for each addon record.
        minimum_record_bytes: usize,
    },
    /// A wire addon count cannot fit the remaining expanded request stream.
    #[error(
        "auth-session addon count {count} cannot fit {available} bytes at {minimum_record_bytes} bytes per minimum record"
    )]
    AuthAddonCountInfeasible {
        /// Raw addon count from the expanded stream.
        count: u32,
        /// Bytes available for addon records after reserving the timestamp.
        available: usize,
        /// Minimum bytes required for each addon record.
        minimum_record_bytes: usize,
    },
    /// A banned-addon count cannot fit the remaining response body.
    #[error("banned-addon count {count} cannot fit {remaining} bytes at 44 bytes per record")]
    BannedAddonCountInfeasible {
        /// Raw banned-addon count from the wire.
        count: u32,
        /// Bytes remaining after the count word.
        remaining: usize,
    },
    /// The zlib output length disagrees with the auth-session size word.
    #[error("auth-session addon stream declares {declared} bytes, but expands to {actual}")]
    ExpandedAddonSizeMismatch {
        /// Declared expanded size from the wire.
        declared: u32,
        /// Actual expanded stream size.
        actual: usize,
    },
    /// A required collection could not reserve owned storage.
    #[error("could not reserve {field}")]
    Allocation {
        /// Collection or owned field requiring storage.
        field: &'static str,
        /// Standard-library allocation failure.
        #[source]
        source: TryReserveError,
    },
    /// A checked wire-size calculation or narrowing conversion failed.
    #[error("world authentication length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose length could not be represented.
        field: &'static str,
    },
}
