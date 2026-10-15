//! Bounded zlib compression primitives used by world packet envelopes.

use std::collections::TryReserveError;

use flate2::Compress;
use flate2::Compression;
use flate2::Decompress;
use flate2::FlushCompress;
use flate2::FlushDecompress;
use flate2::Status;

pub use self::error::CompressionError;

mod error;

const STREAM_CHUNK_LENGTH: usize = 4_096;

/// Compression effort selected by the caller; level does not affect wire validity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ZlibCompressionLevel {
    /// Emit stored DEFLATE blocks without attempting to reduce size.
    None,
    /// Favor speed over compression ratio.
    Fast,
    /// Use backend's balanced default level.
    Default,
    /// Favor compression ratio over speed.
    Best,
}

impl ZlibCompressionLevel {
    fn flate2_level(self) -> Compression {
        match self {
            Self::None => Compression::none(),
            Self::Fast => Compression::fast(),
            Self::Default => Compression::default(),
            Self::Best => Compression::best(),
        }
    }
}

/// Compresses all `input` bytes into one zlib-wrapped DEFLATE stream.
///
/// The compressor uses bounded scratch storage and fallible output reservations.
/// `ZlibCompressionLevel` affects output size and speed only, not protocol
/// compatibility. Empty input produces a valid empty zlib stream.
///
/// # Errors
///
/// Returns a typed compression, checked-length, or allocation error. No partial
/// output is returned on failure.
#[must_use = "handle zlib compression errors"]
pub fn compress_zlib(
    input: &[u8],
    level: ZlibCompressionLevel,
) -> Result<Vec<u8>, CompressionError> {
    let mut compressor = Compress::new(level.flate2_level(), true);
    let mut output = Vec::new();
    let mut scratch = [0_u8; STREAM_CHUNK_LENGTH];

    loop {
        let input_offset = usize::try_from(compressor.total_in()).map_err(|_| {
            CompressionError::LengthOverflow {
                field: "compressed input offset",
            }
        })?;
        let remaining_input =
            input
                .get(input_offset..)
                .ok_or(CompressionError::LengthOverflow {
                    field: "compressed input boundary",
                })?;
        let previous_input = compressor.total_in();
        let previous_output = compressor.total_out();
        let status = compressor
            .compress(remaining_input, &mut scratch, FlushCompress::Finish)
            .map_err(|source| CompressionError::Compression { source })?;
        let consumed = usize::try_from(compressor.total_in().checked_sub(previous_input).ok_or(
            CompressionError::LengthOverflow {
                field: "compressed input progress",
            },
        )?)
        .map_err(|_| CompressionError::LengthOverflow {
            field: "compressed input progress",
        })?;
        let produced = usize::try_from(compressor.total_out().checked_sub(previous_output).ok_or(
            CompressionError::LengthOverflow {
                field: "compressed output progress",
            },
        )?)
        .map_err(|_| CompressionError::LengthOverflow {
            field: "compressed output progress",
        })?;
        append_output(&mut output, &scratch, produced)?;

        if status == Status::StreamEnd {
            let consumed_end =
                input_offset
                    .checked_add(consumed)
                    .ok_or(CompressionError::LengthOverflow {
                        field: "compressed input end",
                    })?;
            if consumed_end != input.len() {
                return Err(CompressionError::CompressionInputMismatch {
                    expected: input.len(),
                    consumed: consumed_end,
                });
            }
            return Ok(output);
        }
        if consumed == 0 && produced == 0 {
            return Err(CompressionError::CompressionNoProgress);
        }
    }
}

/// Inflates exactly one zlib stream, enforcing `output_limit` while expanding.
///
/// The input must contain exactly one complete zlib stream. Trailing bytes,
/// including concatenated zlib streams, are rejected. The limit is caller policy,
/// not a native packet validity rule; exhaustion is reported distinctly from
/// malformed or truncated streams.
///
/// # Errors
///
/// Returns a typed malformed/incomplete/trailing-stream, output-limit,
/// checked-length, or allocation error. No partial output is returned on failure.
#[must_use = "handle zlib decompression errors"]
pub fn decompress_zlib(input: &[u8], output_limit: usize) -> Result<Vec<u8>, CompressionError> {
    let mut decompressor = Decompress::new(true);
    let mut output = Vec::new();
    let mut scratch = [0_u8; STREAM_CHUNK_LENGTH];

    loop {
        let input_offset = usize::try_from(decompressor.total_in()).map_err(|_| {
            CompressionError::LengthOverflow {
                field: "decompressed input offset",
            }
        })?;
        let remaining_input =
            input
                .get(input_offset..)
                .ok_or(CompressionError::LengthOverflow {
                    field: "decompressed input boundary",
                })?;
        let remaining_output =
            output_limit
                .checked_sub(output.len())
                .ok_or(CompressionError::LengthOverflow {
                    field: "decompression output limit",
                })?;
        let scratch_length = if remaining_output >= STREAM_CHUNK_LENGTH {
            STREAM_CHUNK_LENGTH
        } else {
            remaining_output
                .checked_add(1)
                .ok_or(CompressionError::LengthOverflow {
                    field: "decompression limit probe",
                })?
        };
        let scratch_output =
            scratch
                .get_mut(..scratch_length)
                .ok_or(CompressionError::LengthOverflow {
                    field: "decompression scratch boundary",
                })?;
        let previous_input = decompressor.total_in();
        let previous_output = decompressor.total_out();
        let status = decompressor
            .decompress(remaining_input, scratch_output, FlushDecompress::None)
            .map_err(|source| CompressionError::Decompression { source })?;
        let consumed = usize::try_from(decompressor.total_in().checked_sub(previous_input).ok_or(
            CompressionError::LengthOverflow {
                field: "decompressed input progress",
            },
        )?)
        .map_err(|_| CompressionError::LengthOverflow {
            field: "decompressed input progress",
        })?;
        let produced = usize::try_from(
            decompressor
                .total_out()
                .checked_sub(previous_output)
                .ok_or(CompressionError::LengthOverflow {
                    field: "decompressed output progress",
                })?,
        )
        .map_err(|_| CompressionError::LengthOverflow {
            field: "decompressed output progress",
        })?;

        if produced > remaining_output {
            return Err(CompressionError::OutputLimitExceeded {
                limit: output_limit,
            });
        }
        append_output(&mut output, &scratch, produced)?;

        if status == Status::StreamEnd {
            let consumed_end =
                input_offset
                    .checked_add(consumed)
                    .ok_or(CompressionError::LengthOverflow {
                        field: "decompressed input end",
                    })?;
            let trailing_bytes =
                input
                    .len()
                    .checked_sub(consumed_end)
                    .ok_or(CompressionError::LengthOverflow {
                        field: "decompressed trailing input",
                    })?;
            if trailing_bytes != 0 {
                return Err(CompressionError::TrailingInput { trailing_bytes });
            }
            return Ok(output);
        }
        if consumed == 0 && produced == 0 {
            if remaining_input.is_empty() {
                return Err(CompressionError::IncompleteStream);
            }
            return Err(CompressionError::DecompressionNoProgress);
        }
    }
}

fn append_output(
    output: &mut Vec<u8>,
    scratch: &[u8; STREAM_CHUNK_LENGTH],
    produced: usize,
) -> Result<(), CompressionError> {
    let bytes = scratch
        .get(..produced)
        .ok_or(CompressionError::LengthOverflow {
            field: "compression scratch output",
        })?;
    output
        .try_reserve(produced)
        .map_err(|source: TryReserveError| CompressionError::Allocation { source })?;
    output.extend_from_slice(bytes);
    Ok(())
}
