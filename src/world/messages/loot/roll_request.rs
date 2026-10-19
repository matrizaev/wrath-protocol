//! Wire message: `CMSG_LOOT_ROLL` (C→S, opcode `0x02A0`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client loot-roll choice request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLootRoll {
    /// Full rolled-item GUID.
    pub item: Guid,
    /// Raw item-slot word.
    pub item_slot: u32,
    /// Raw vote byte; values are not narrowed to known choices.
    pub vote: u8,
}

impl CmsgLootRoll {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02A0;

    /// Decodes one complete 13-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self {
            item: Guid::read_full(&mut reader)?,
            item_slot: reader.read_u32_le()?,
            vote: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        13
    }

    /// Encodes full GUID, slot and raw vote byte.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.item.value())?;
        writer.write_u32_le(self.item_slot)?;
        writer.write_u8(self.vote)?;
        Ok(writer.finish())
    }
}
