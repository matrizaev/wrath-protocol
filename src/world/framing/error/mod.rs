use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure while reading or preparing one unencrypted world frame.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FrameError {
    /// Client header size does not include its four-byte opcode.
    #[error("client frame size {size} is smaller than its four-byte opcode")]
    ClientSizeUnderflow {
        /// Declared size, including the client opcode.
        size: u16,
    },
    /// Server header size does not include its two-byte opcode.
    #[error("server frame size {size} is smaller than its two-byte opcode")]
    ServerSizeUnderflow {
        /// Declared size, including the server opcode.
        size: u32,
    },
    /// Client frame body exceeds the representable u16 size field.
    #[error("client frame body length {body_length} exceeds maximum {maximum}")]
    ClientFrameTooLarge {
        /// Requested body length.
        body_length: usize,
        /// Largest body representable by the client size field.
        maximum: usize,
    },
    /// Server frame body exceeds the representable 23-bit size field.
    #[error("server frame body length {body_length} exceeds maximum {maximum}")]
    ServerFrameTooLarge {
        /// Requested body length.
        body_length: usize,
        /// Largest body representable by the server size field.
        maximum: usize,
    },
    /// Exact-frame decoding received a valid prefix that needs more input.
    #[error("incomplete world frame: need {minimum_total} bytes, have {available}")]
    Incomplete {
        /// Total input length required for the next parsing step.
        minimum_total: usize,
        /// Input length supplied to the exact decoder.
        available: usize,
    },
    /// Checked frame-length arithmetic overflowed.
    #[error("world frame length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose length arithmetic overflowed.
        field: &'static str,
    },
    /// A complete frame was followed by extra bytes.
    #[error("{remaining} trailing bytes after world frame at offset {offset}")]
    TrailingBytes {
        /// Offset of the first byte after the decoded frame.
        offset: usize,
        /// Number of bytes after the decoded frame.
        remaining: usize,
    },
    /// Shared checked byte-reader failure.
    #[error("world frame read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared fallible output-buffer failure.
    #[error("world frame preparation failed: {0}")]
    Write(#[from] WriteError),
}
