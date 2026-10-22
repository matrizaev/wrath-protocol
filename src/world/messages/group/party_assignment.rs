//! Party-role assignment request (`MSG_PARTY_ASSIGNMENT`, `0x038E`).

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client party-role assignment request. Fields retain wire values without
/// imposing party-role or boolean policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPartyAssignment {
    /// Raw role selector byte.
    pub role: u8,
    /// Raw apply/clear byte; native sender writes `1` or `0`.
    pub apply: u8,
    /// Full eight-byte player GUID.
    pub player: Guid,
}

impl CmsgPartyAssignment {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x038E;

    /// Decodes role byte, apply byte, and full GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            role: reader.read_u8()?,
            apply: reader.read_u8()?,
            player: Guid::read_full(&mut reader)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact ten-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        10
    }

    /// Encodes raw role/apply bytes and full GUID.
    ///
    /// # Errors
    /// Returns output-allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.role)?;
        writer.write_u8(self.apply)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }
}
