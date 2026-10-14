use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure while validating, decoding, or encoding login transfer packets.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TransferError {
    /// Shared bounded-reader failure.
    #[error("transfer packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("transfer packet write failed: {0}")]
    Write(#[from] WriteError),
    /// Packet opcode differs from the expected direction-specific opcode.
    #[error("unexpected transfer packet opcode {actual:#04x}")]
    UnexpectedOpcode {
        /// Opcode byte found in the packet.
        actual: u8,
    },
    /// Filename exceeds the native reader's 254-byte limit.
    #[error("transfer filename has {actual} bytes; maximum is {maximum}")]
    FilenameTooLong {
        /// Actual filename byte count.
        actual: usize,
        /// Largest filename accepted by the native reader.
        maximum: usize,
    },
    /// Transfer chunk exceeds its native u16 byte count.
    #[error("transfer chunk has {actual} bytes; maximum is {maximum}")]
    ChunkTooLong {
        /// Actual chunk byte count.
        actual: usize,
        /// Largest chunk representable by the wire count.
        maximum: usize,
    },
    /// Decoded owned storage could not be reserved.
    #[error("could not reserve decoded transfer packet storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked packet-size arithmetic overflowed.
    #[error("transfer packet length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
