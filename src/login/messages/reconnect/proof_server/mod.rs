//! Server reconnect proof reply codec.
//!
//! Wire message: `CMD_AUTH_RECONNECT_PROOF_Server` (S→C, opcode `0x03`).

use super::{
    PROOF_OPCODE, ReconnectError, SERVER_PROOF_FAILURE_LENGTH, SERVER_PROOF_SUCCESS_LENGTH,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::login::messages::result::{LoginFailure, LoginResult};

/// Complete server-to-client reconnect proof result, including opcode `0x03`.
///
/// Success carries a raw `u16` flags word. Every nonzero result has no tail;
/// result `0x04` does not select flags for this reconnect message.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgReconnectProofReply {
    /// Successful reconnect with preserved raw flags.
    Success {
        /// All bits from the server's flags word.
        flags: u16,
    },
    /// Nonzero failure result with no tail.
    Failure(LoginFailure),
}

impl SmsgReconnectProofReply {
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
            Self::Success { .. } => SERVER_PROOF_SUCCESS_LENGTH,
            Self::Failure(_) => SERVER_PROOF_FAILURE_LENGTH,
        }
    }

    /// Returns server reconnect-proof opcode `0x03`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        PROOF_OPCODE
    }

    /// Decodes exactly one complete server reconnect proof reply packet.
    ///
    /// Layout: opcode `03`, result `u8`; result zero adds raw flags `u16LE`.
    /// Every nonzero result, including `04`, ends after the result byte.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing bytes, wrong opcode,
    /// allocation or checked size failures. Unknown nonzero result bytes are
    /// preserved and select the same two-byte failure shape.
    pub fn decode_packet(input: &[u8]) -> Result<Self, ReconnectError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != PROOF_OPCODE {
            return Err(ReconnectError::UnexpectedOpcode { actual: opcode });
        }
        let result = LoginResult::from(packet.read_u8()?);
        if result == LoginResult::SUCCESS {
            let flags = packet.read_u16_le()?;
            packet.finish()?;
            Ok(Self::Success { flags })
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
        output.write_u8(PROOF_OPCODE)?;
        output.write_u8(self.result().value())?;
        if let Self::Success { flags } = self {
            output.write_u16_le(*flags)?;
        }
        Ok(output.finish())
    }
}
