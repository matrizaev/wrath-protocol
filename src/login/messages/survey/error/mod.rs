use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure while validating or encoding a client survey-result packet.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SurveyResultError {
    /// Shared bounded-reader failure.
    #[error("survey-result packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("survey-result packet write failed: {0}")]
    Write(#[from] WriteError),
    /// Packet opcode differs from client survey opcode `0x04`.
    #[error("unexpected survey-result opcode {actual:#04x}")]
    UnexpectedOpcode {
        /// Opcode byte found in packet.
        actual: u8,
    },
    /// Report exceeds its native two-byte count.
    #[error("survey report has {actual} bytes; maximum is {maximum}")]
    ReportTooLong {
        /// Actual report byte count.
        actual: usize,
        /// Largest representable report byte count.
        maximum: usize,
    },
    /// Decoded report storage could not be reserved.
    #[error("could not reserve decoded survey report storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked packet-size arithmetic overflowed.
    #[error("survey-result packet length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
