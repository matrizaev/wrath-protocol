use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding an LFG message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LfgError {
    /// Input truncation, trailing bytes, or checked read failure.
    #[error("LFG body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked write failure.
    #[error("LFG body write failed: {0}")]
    Write(#[from] WriteError),
    /// Raw wire-string validation or length calculation failed.
    #[error("LFG string primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A collection does not fit its native count field.
    #[error("LFG field {field} has {count} entries; maximum is {maximum}")]
    CountTooLarge {
        /// Counted field whose native width was exceeded.
        field: &'static str,
        /// Number of provided entries.
        count: usize,
        /// Maximum representable number of entries.
        maximum: usize,
    },
    /// A native fixed-size field cannot contain the supplied bytes.
    #[error("LFG field {field} uses {length} wire bytes; maximum is {maximum}")]
    FieldTooLarge {
        /// Field whose native bound was exceeded.
        field: &'static str,
        /// Supplied wire width including any terminator.
        length: usize,
        /// Maximum supported wire width.
        maximum: usize,
    },
    /// Conditional fields disagree with their raw selector byte.
    #[error("LFG conditional state for {field} does not match selector value {value}")]
    InvalidConditionalState {
        /// Selector field controlling the optional region.
        field: &'static str,
        /// Preserved raw selector value.
        value: u64,
    },
    /// Native client fixed storage or branch coverage does not establish this count.
    #[error("unsupported LFG layout in {field}: {value}")]
    UnsupportedLayout {
        /// Field whose value selects an unreviewed layout.
        field: &'static str,
        /// Raw wire value that selects the unsupported layout.
        value: u64,
    },
}
