use std::collections::TryReserveError;

use thiserror::Error;

/// Failure while reading a bounded byte slice.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ReadError {
    /// Input ended before a requested region was available.
    #[error("truncated input at byte {offset}: needed {needed} bytes, {remaining} remain")]
    Truncated {
        /// Offset where the requested region begins.
        offset: usize,
        /// Number of bytes requested.
        needed: usize,
        /// Number of bytes available from `offset`.
        remaining: usize,
    },
    /// Allocating an owned wire-byte region failed.
    #[error("could not reserve owned input bytes")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// A NUL-terminated field ended before its terminator appeared.
    #[error("missing NUL terminator at byte {offset}")]
    MissingTerminator {
        /// Start offset of the unterminated field.
        offset: usize,
    },
    /// Bytes remain after a complete value was decoded.
    #[error("{remaining} trailing bytes at offset {offset}")]
    TrailingBytes {
        /// Offset of the first trailing byte.
        offset: usize,
        /// Number of trailing bytes.
        remaining: usize,
    },
    /// Checked reader offset arithmetic overflowed.
    #[error("reader offset arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose offset arithmetic overflowed.
        field: &'static str,
    },
}

/// Failure while preparing an owned byte buffer.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum WriteError {
    /// Checked output size arithmetic overflowed.
    #[error("output length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// The requested output capacity could not be reserved.
    #[error("could not reserve output buffer")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
}
