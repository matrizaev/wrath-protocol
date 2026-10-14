use std::collections::TryReserveError;
use std::str::Utf8Error;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure while validating or encoding a build-12340 login challenge request.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ChallengeError {
    /// Shared bounded-reader failure.
    #[error("challenge packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared bounded-writer failure.
    #[error("challenge packet write failed: {0}")]
    Write(#[from] WriteError),
    /// Opcode is not one of the two challenge requests handled by this codec.
    #[error("unexpected challenge-request opcode {actual:#04x}")]
    UnexpectedOpcode {
        /// Opcode byte found in the packet.
        actual: u8,
    },
    /// Login protocol version is not version 8.
    #[error("unsupported login protocol version {actual}")]
    UnsupportedProtocol {
        /// Protocol version byte found in the packet.
        actual: u8,
    },
    /// Declared body length is outside the native u8-name representation.
    #[error("invalid challenge body length {actual}; expected {minimum}..={maximum}")]
    InvalidBodyLength {
        /// Body length declared by the packet.
        actual: u16,
        /// Smallest representable challenge body.
        minimum: u16,
        /// Largest representable challenge body.
        maximum: u16,
    },
    /// Game-name bytes differ from the required `WoW\0` constant.
    #[error("invalid game tag {actual:02x?}")]
    InvalidGameTag {
        /// Four game-name bytes found in the packet.
        actual: [u8; 4],
    },
    /// Version tuple or build differs from the supported build-12340 client.
    #[error("unsupported client version {version:?}, build {build}")]
    UnsupportedClient {
        /// Three version bytes found in the packet.
        version: [u8; 3],
        /// Build number found in the packet.
        build: u16,
    },
    /// Body length does not equal the fixed body size plus the name byte count.
    #[error("body length {body_length} contradicts account byte length {name_bytes}")]
    InconsistentNameLength {
        /// Body length declared in the packet header.
        body_length: u16,
        /// Account-name byte count declared in the body.
        name_bytes: u8,
    },
    /// Account-name bytes are not valid UTF-8.
    #[error("invalid UTF-8 in account name at packet byte {offset}")]
    InvalidAccountUtf8 {
        /// Absolute packet offset of the first invalid UTF-8 byte.
        offset: usize,
        /// UTF-8 validation failure.
        #[source]
        source: Utf8Error,
    },
    /// An account name cannot fit its one-byte wire length.
    #[error("account name is {actual} bytes; maximum is {maximum}")]
    AccountNameTooLong {
        /// UTF-8 byte length of the supplied account name.
        actual: usize,
        /// Maximum representable account-name byte length.
        maximum: usize,
    },
    /// Decoded account-name storage could not be reserved.
    #[error("could not reserve decoded account-name storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked packet/body length arithmetic overflowed.
    #[error("challenge length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
