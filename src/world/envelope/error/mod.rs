use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::compression::CompressionError;
use crate::world::envelope::server_payload::ServerPayloadError;
use crate::world::opcode::ServerOpcode;

/// Failure while composing build-12340 world compression or compound envelopes.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EnvelopeError {
    /// Shared checked input reader failed.
    #[error("world envelope read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared fallible output buffer failed.
    #[error("world envelope preparation failed: {0}")]
    Write(#[from] WriteError),
    /// Bounded zlib operation failed.
    #[error("world envelope zlib operation failed: {0}")]
    Compression(#[from] CompressionError),
    /// A declared nested region does not match the enclosing input boundary.
    #[error("nested region declares {declared} bytes, but {available} bytes remain")]
    RegionLengthMismatch {
        /// Declared region length, excluding its own prefix where applicable.
        declared: u32,
        /// Bytes available inside the enclosing body.
        available: usize,
    },
    /// Inflated output length differs from its leading declaration.
    #[error("inflated body declares {declared} bytes, actual length is {actual}")]
    InflatedLengthMismatch {
        /// Declared inflated length.
        declared: u32,
        /// Actual inflated output length.
        actual: usize,
    },
    /// Mini-message length is too short to hold its u16 opcode.
    #[error("mini-message length {length} is smaller than two-byte opcode")]
    MiniMoveLengthTooShort {
        /// Declared mini-message length, excluding its own u8 prefix.
        length: u8,
    },
    /// Mini-message payload plus its opcode exceeds the u8 length field.
    #[error("mini-message opcode and {body_length} body bytes exceed maximum {maximum}")]
    MiniMoveTooLong {
        /// Opcode-specific body length.
        body_length: usize,
        /// Largest allowed opcode-specific body length.
        maximum: usize,
    },
    /// Owned mini-message list allocation failed.
    #[error("could not reserve mini-message list")]
    MiniMoveAllocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Owned mini-message body allocation failed.
    #[error("could not reserve mini-message body")]
    MiniMoveBodyAllocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// An outer-to-inner `SMSG_MULTIPLE_PACKETS` sequence chain is empty.
    #[error("multiple-packets sequence chain must contain a root sequence")]
    EmptyMultiplePacketsChain,
    /// Payload storage for a multiple-packets chain could not be reserved.
    #[error("could not reserve multiple-packets payload arena")]
    MultiplePacketsPayloadAllocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Sequence-end storage for a multiple-packets chain could not be reserved.
    #[error("could not reserve multiple-packets sequence boundaries")]
    MultiplePacketsSequenceAllocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Ordered caller context was missing or left unused after server decoding.
    #[error("server payload context failed: {source}")]
    ServerPayloadContext {
        /// Typed context failure from the shared payload cursor.
        #[source]
        source: Box<ServerPayloadError>,
    },
    /// A child payload's size or encoding failed.
    #[error("multiple-packets payload {opcode:?} codec failed: {source}")]
    MultiplePacketsPayloadCodec {
        /// Server opcode represented by the payload.
        opcode: ServerOpcode,
        /// Typed owner-codec failure.
        #[source]
        source: Box<ServerPayloadError>,
    },
    /// A nested child payload failed after its opcode was read.
    #[error("multiple-packets child {opcode:?} failed at body offset {offset}: {source}")]
    MultiplePacketsChild {
        /// Server opcode selected for the child.
        opcode: ServerOpcode,
        /// Absolute offset of the child opcode in the outer body.
        offset: usize,
        /// Typed resolver or owning-codec failure.
        #[source]
        source: Box<ServerPayloadError>,
    },
    /// A suffix-consuming child is not final in the last sequence.
    #[error(
        "suffix-consuming child {opcode:?} at sequence {sequence_index}, message {message_index} must be last"
    )]
    SuffixConsumerNotLast {
        /// Zero-based sequence index, root first.
        sequence_index: usize,
        /// Zero-based message index within its sequence.
        message_index: usize,
        /// Opcode of the suffix-consuming payload.
        opcode: ServerOpcode,
    },
    /// Checked envelope length arithmetic or narrowing conversion failed.
    #[error("world envelope length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose length arithmetic failed.
        field: &'static str,
    },
    /// Encoded body exceeded a caller-supplied output bound.
    #[error("encoded world body length {attempted} exceeds caller limit {maximum}")]
    EncodedBodyLimitExceeded {
        /// Minimum body length required by the next complete child.
        attempted: usize,
        /// Caller-supplied maximum body length.
        maximum: usize,
    },
}
