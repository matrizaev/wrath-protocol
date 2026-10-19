//! Wire message: `CMSG_LOOT_MASTER_GIVE` (C→S, opcode `0x02A3`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Master-loot assignment request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLootMasterGive {
    /// Full loot-source GUID.
    pub loot: Guid,
    /// Raw loot-slot byte.
    pub slot_id: u8,
    /// Full recipient-player GUID.
    pub player: Guid,
}

impl CmsgLootMasterGive {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02A3;

    /// Decodes one complete 17-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self {
            loot: Guid::read_full(&mut reader)?,
            slot_id: reader.read_u8()?,
            player: Guid::read_full(&mut reader)?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        17
    }

    /// Encodes both full GUIDs and raw slot byte.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.loot.value())?;
        writer.write_u8(self.slot_id)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }
}
