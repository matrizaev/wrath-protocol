use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure decoding or encoding a reviewed auction message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AuctionError {
    /// Input truncation, missing NUL terminator, or forbidden trailing bytes.
    #[error("auction body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked size arithmetic failed.
    #[error("auction body write failed: {0}")]
    Write(#[from] WriteError),
    /// A count cannot fit its wire width.
    #[error("auction {field} count {count} does not fit u32")]
    CountOverflow {
        /// Count field whose wire-width conversion failed.
        field: &'static str,
        /// Collection length that could not be represented.
        count: usize,
    },
    /// A native bounded count was exceeded.
    #[error("auction {field} count {count} exceeds native maximum {maximum}")]
    CountOutOfRange {
        /// Count field that exceeded its native range.
        field: &'static str,
        /// Observed count.
        count: usize,
        /// Maximum count emitted by the build-12340 client.
        maximum: usize,
    },
    /// Checked count or body-size arithmetic failed.
    #[error("auction length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// A C-string content value contains an embedded terminator.
    #[error("auction {field} contains an embedded NUL at byte {offset}")]
    EmbeddedNul {
        /// String field that contains the terminator.
        field: &'static str,
        /// Offset of the first embedded NUL.
        offset: usize,
    },
    /// A native fixed-size C-string buffer cannot hold this content and terminator.
    #[error("auction {field} length {length} exceeds native maximum {maximum}")]
    StringTooLong {
        /// String field that exceeded its native buffer.
        field: &'static str,
        /// Observed content width excluding NUL; decoder reports proven minimum.
        length: usize,
        /// Maximum content bytes before the required NUL.
        maximum: usize,
    },
    /// Command-result variant does not match its native result/action selectors.
    #[error("auction command-result variant mismatches action {action} and result {result}")]
    CommandResultMismatch {
        /// Raw action selector.
        action: u32,
        /// Raw result selector.
        result: u32,
    },
}
