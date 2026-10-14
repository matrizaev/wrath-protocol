use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::login::messages::result::LoginResultError;

/// Failure while validating or encoding a reconnect login packet.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ReconnectError {
    /// Shared bounded-reader failure.
    #[error("reconnect packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("reconnect packet write failed: {0}")]
    Write(#[from] WriteError),
    /// Packet opcode differs from the expected direction-specific opcode.
    #[error("unexpected reconnect packet opcode {actual:#04x}")]
    UnexpectedOpcode {
        /// Opcode byte found in packet.
        actual: u8,
    },
    /// Telemetry record count exceeds its one-byte native width.
    #[error("telemetry key count {actual} exceeds maximum {maximum}")]
    TooManyKeys {
        /// Actual number of telemetry records.
        actual: usize,
        /// Largest representable record count.
        maximum: usize,
    },
    /// Decoded owned storage could not be reserved.
    #[error("could not reserve decoded reconnect proof storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked packet-size arithmetic overflowed.
    #[error("reconnect packet length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// Failure-only conversion rejected success after a nonzero branch check.
    #[error("result {0} could not be represented as a reconnect failure")]
    FailureResult(#[from] LoginResultError),
}
