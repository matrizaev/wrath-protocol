use std::collections::TryReserveError;

use flate2::CompressError;
use flate2::DecompressError;
use thiserror::Error;

/// Failure while compressing or inflating one complete zlib stream.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CompressionError {
    /// The zlib stream is malformed.
    #[error("zlib decompression failed")]
    Decompression {
        /// Backend zlib/DEFLATE failure.
        #[source]
        source: DecompressError,
    },
    /// The input ended before the zlib stream reached its checksum boundary.
    #[error("incomplete zlib stream")]
    IncompleteStream,
    /// The backend made no progress on a nonempty compressed input region.
    #[error("zlib decompression made no progress")]
    DecompressionNoProgress,
    /// A complete zlib stream was followed by bytes or another stream.
    #[error("{trailing_bytes} trailing bytes after zlib stream")]
    TrailingInput {
        /// Number of bytes after the first complete stream.
        trailing_bytes: usize,
    },
    /// Expansion would exceed the caller-selected output limit.
    #[error("zlib output exceeds caller limit {limit}")]
    OutputLimitExceeded {
        /// Maximum output bytes selected by the caller.
        limit: usize,
    },
    /// The compressor failed while producing a zlib stream.
    #[error("zlib compression failed")]
    Compression {
        /// Backend DEFLATE failure.
        #[source]
        source: CompressError,
    },
    /// The compressor made no progress before completing the stream.
    #[error("zlib compression made no progress")]
    CompressionNoProgress,
    /// The compressor ended without consuming every supplied input byte.
    #[error("zlib compressor consumed {consumed} of {expected} input bytes")]
    CompressionInputMismatch {
        /// Supplied input length.
        expected: usize,
        /// Number of input bytes consumed by the backend.
        consumed: usize,
    },
    /// Output allocation failed.
    #[error("could not reserve zlib output buffer")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked stream offset or output arithmetic overflowed.
    #[error("zlib length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose arithmetic overflowed.
        field: &'static str,
    },
}
