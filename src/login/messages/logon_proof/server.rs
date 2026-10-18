//! Server logon proof reply codec.
//!
//! Wire message: `CMD_AUTH_LOGON_PROOF_Server` (S→C, opcode `0x01`).

use super::{
    LoginProofFailure, LogonProofError, LogonProofSuccess, SERVER_PROOF_OPCODE, SmsgLogonProofReply,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::login::messages::result::LoginResult;

impl SmsgLogonProofReply {
    /// Decodes exactly one complete server-to-client proof result packet.
    ///
    /// Result `00` carries M2, account flags, survey ID, and logon flags
    /// (32 bytes total). Result `04` alone carries a raw u16 flags word
    /// (4 bytes total). Every other nonzero result ends after its result byte
    /// (2 bytes total). No buffer-length heuristic selects a tail.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing bytes, or wrong opcode.
    pub fn decode_packet(input: &[u8]) -> Result<Self, LogonProofError> {
        let mut packet = Reader::new(input);
        let reply = Self::decode_from(&mut packet)?;
        packet.finish()?;
        Ok(reply)
    }

    /// Decodes one complete result packet prefix from concatenated login bytes.
    ///
    /// Returns decoded reply and consumed byte count. Result `04` consumes four
    /// bytes; every other nonzero result consumes two, regardless of following
    /// bytes in `input`.
    ///
    /// # Errors
    ///
    /// Returns typed errors if the selected layout is truncated or opcode is
    /// wrong. Bytes after the selected packet remain unconsumed.
    pub fn decode_prefix(input: &[u8]) -> Result<(Self, usize), LogonProofError> {
        let mut packet = Reader::new(input);
        let reply = Self::decode_from(&mut packet)?;
        Ok((reply, packet.position()))
    }

    fn decode_from(packet: &mut Reader<'_>) -> Result<Self, LogonProofError> {
        let opcode = packet.read_u8()?;
        if opcode != SERVER_PROOF_OPCODE {
            return Err(LogonProofError::UnexpectedOpcode { actual: opcode });
        }
        let result = LoginResult::from(packet.read_u8()?);
        match result.value() {
            0 => {
                let server_proof = packet.read_array::<20>()?;
                let account_flags = packet.read_u32_le()?;
                let survey_id = packet.read_u32_le()?;
                let logon_flags = packet.read_u16_le()?;
                Ok(Self::Success(LogonProofSuccess::new(
                    server_proof,
                    account_flags,
                    survey_id,
                    logon_flags,
                )))
            }
            4 => Ok(Self::UnknownAccount {
                flags: packet.read_u16_le()?,
            }),
            _ => Ok(Self::Failure(LoginProofFailure::try_from(result)?)),
        }
    }

    /// Encodes this result as a newly allocated complete packet.
    ///
    /// Output capacity is reserved for the exact selected result shape before
    /// writing. A failure returns no partial buffer to callers.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, LogonProofError> {
        let mut output = Writer::with_capacity(self.encoded_packet_len())?;
        output.write_u8(SERVER_PROOF_OPCODE)?;
        output.write_u8(self.result().value())?;
        match self {
            Self::Success(success) => {
                output.write_bytes(&success.server_proof)?;
                output.write_u32_le(success.account_flags)?;
                output.write_u32_le(success.survey_id)?;
                output.write_u16_le(success.logon_flags)?;
            }
            Self::UnknownAccount { flags } => output.write_u16_le(*flags)?,
            Self::Failure(_) => {}
        }
        Ok(output.finish())
    }
}
