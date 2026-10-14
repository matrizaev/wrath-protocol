use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure while validating or encoding a logon proof packet.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LogonProofError {
    /// Shared bounded-reader failure.
    #[error("logon proof packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("logon proof packet write failed: {0}")]
    Write(#[from] WriteError),
    /// Packet opcode differs from expected `0x01`.
    #[error("unexpected logon proof opcode {actual:#04x}")]
    UnexpectedOpcode {
        /// Opcode byte found in packet.
        actual: u8,
    },
    /// Count does not fit its native one-byte field.
    #[error("{field} count {actual} exceeds maximum {maximum}")]
    CountTooLarge {
        /// Counted field name.
        field: &'static str,
        /// Actual element or byte count.
        actual: usize,
        /// Largest representable count.
        maximum: usize,
    },
    /// Failure wrapper was given success or result `0x04`.
    #[error("result {actual:#04x} cannot use generic proof-failure layout")]
    InvalidFailureResult {
        /// Invalid raw result byte.
        actual: u8,
    },
    /// Extra mask bits overlap known independent security bits.
    #[error("extra security bits {actual:#04x} overlap known bits")]
    InvalidExtraSecurityBits {
        /// Supplied extra mask bits.
        actual: u8,
    },
    /// Decoded owned storage could not be reserved.
    #[error("could not reserve decoded logon proof storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked packet-size arithmetic overflowed.
    #[error("logon proof packet length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
