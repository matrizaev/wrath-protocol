use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::login::messages::result::LoginResultError;

/// Failure while validating or encoding a server logon challenge reply.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LogonChallengeError {
    /// Shared bounded-reader failure.
    #[error("logon challenge packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("logon challenge packet write failed: {0}")]
    Write(#[from] WriteError),
    /// Packet opcode differs from server logon challenge opcode `0x00`.
    #[error("unexpected server logon challenge opcode {actual:#04x}")]
    UnexpectedOpcode {
        /// Opcode byte found in the packet.
        actual: u8,
    },
    /// Reserved/protocol byte must be zero for this reply.
    #[error("invalid reserved logon challenge byte {actual:#04x}")]
    InvalidReserved {
        /// Reserved byte found in the packet.
        actual: u8,
    },
    /// Result-to-failure conversion found success where failure was required.
    #[error("invalid failure result: {0}")]
    FailureResult(#[from] LoginResultError),
    /// A success parameter array exceeds its one-byte count field.
    #[error("{field} has {actual} bytes; maximum is {maximum}")]
    ParameterTooLong {
        /// Parameter array whose count does not fit.
        field: &'static str,
        /// Actual parameter byte length.
        actual: usize,
        /// Largest representable parameter length.
        maximum: usize,
    },
    /// Matrix extension selected with zero challenge count.
    #[error("matrix challenge count must be nonzero, got {actual}")]
    InvalidMatrixChallengeCount {
        /// Invalid matrix challenge count.
        actual: u8,
    },
    /// Extra security bits overlapped known extension-presence bits.
    #[error("extra security bits {actual:#04x} overlap known bits")]
    InvalidExtraSecurityBits {
        /// Supplied extra-bit value.
        actual: u8,
    },
    /// Decoded owned field storage could not be reserved.
    #[error("could not reserve decoded logon challenge parameter storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked complete packet length arithmetic overflowed.
    #[error("logon challenge packet length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
