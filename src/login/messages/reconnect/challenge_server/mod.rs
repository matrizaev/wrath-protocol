//! Server reconnect challenge reply codec.
//!
//! Wire message: `CMD_AUTH_RECONNECT_CHALLENGE_Server` (S→C, opcode `0x02`).

use std::fmt;

use super::{CHALLENGE_FAILURE_LENGTH, CHALLENGE_OPCODE, CHALLENGE_SUCCESS_LENGTH, ReconnectError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::login::messages::result::{LoginFailure, LoginResult};

/// Complete server-to-client reconnect challenge reply, including opcode `0x02`.
///
/// Success carries challenge `[16]` and checksum salt `[16]` after result `0`.
/// Every nonzero result, including unknown values, ends after its result byte.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgReconnectChallengeReply {
    /// Successful challenge and checksum salt.
    Success {
        /// Raw 16-byte reconnect challenge.
        challenge: [u8; 16],
        /// Raw 16-byte checksum salt.
        checksum_salt: [u8; 16],
    },
    /// Nonzero failure result with no success tail.
    Failure(LoginFailure),
}

impl SmsgReconnectChallengeReply {
    /// Returns raw result selector without interpreting unknown values.
    pub const fn result(&self) -> LoginResult {
        match self {
            Self::Success { .. } => LoginResult::SUCCESS,
            Self::Failure(failure) => failure.result(),
        }
    }

    /// Returns exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        match self {
            Self::Success { .. } => CHALLENGE_SUCCESS_LENGTH,
            Self::Failure(_) => CHALLENGE_FAILURE_LENGTH,
        }
    }

    /// Returns server reconnect-challenge opcode `0x02`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        CHALLENGE_OPCODE
    }

    /// Decodes exactly one complete reconnect challenge reply packet.
    ///
    /// Layout: opcode `02`, result `u8`; result zero adds challenge `[16]` and
    /// checksum salt `[16]`. Every nonzero result ends after the result byte.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing bytes, wrong opcode,
    /// allocation or checked size failures. All nonzero result bytes are
    /// preserved and select the same failure shape.
    pub fn decode_packet(input: &[u8]) -> Result<Self, ReconnectError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != CHALLENGE_OPCODE {
            return Err(ReconnectError::UnexpectedOpcode { actual: opcode });
        }
        let result = LoginResult::from(packet.read_u8()?);
        if result == LoginResult::SUCCESS {
            let challenge = packet.read_array::<16>()?;
            let checksum_salt = packet.read_array::<16>()?;
            packet.finish()?;
            Ok(Self::Success {
                challenge,
                checksum_salt,
            })
        } else {
            packet.finish()?;
            Ok(Self::Failure(LoginFailure::try_from(result)?))
        }
    }

    /// Encodes this reply into a newly reserved complete packet.
    ///
    /// Capacity is reserved before writing; a returned failure exposes no
    /// partial output buffer.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, ReconnectError> {
        let mut output = Writer::with_capacity(self.encoded_packet_len())?;
        output.write_u8(CHALLENGE_OPCODE)?;
        output.write_u8(self.result().value())?;
        if let Self::Success {
            challenge,
            checksum_salt,
        } = self
        {
            output.write_bytes(challenge)?;
            output.write_bytes(checksum_salt)?;
        }
        Ok(output.finish())
    }
}

impl fmt::Debug for SmsgReconnectChallengeReply {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success { .. } => formatter
                .debug_struct("SmsgReconnectChallengeReply::Success")
                .field("challenge", &"[REDACTED]")
                .field("checksum_salt", &"[REDACTED]")
                .finish(),
            Self::Failure(failure) => formatter
                .debug_tuple("SmsgReconnectChallengeReply::Failure")
                .field(failure)
                .finish(),
        }
    }
}
