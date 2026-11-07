//! Wire message: `SMSG_LOOT_ROLL` (S→C, opcode `0x02A2`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Individual loot-roll status notification.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootRoll {
    /// Full rolled-item GUID.
    pub creature: Guid,
    /// Raw loot-slot word.
    pub loot_slot: u32,
    /// Full player GUID associated with this roll update.
    pub player: Guid,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw random-suffix word.
    pub item_random_suffix: u32,
    /// Raw random-property word.
    pub item_random_property: u32,
    /// Raw roll-number byte.
    pub roll_number: u8,
    /// Raw vote byte.
    pub vote: u8,
    /// Raw auto-pass byte.
    pub auto_pass: u8,
}

impl SmsgLootRoll {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02A2;

    /// Decodes one complete 35-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        Ok(Self {
            creature: Guid::read_full(reader)?,
            loot_slot: reader.read_u32_le()?,
            player: Guid::read_full(reader)?,
            item_id: reader.read_u32_le()?,
            item_random_suffix: reader.read_u32_le()?,
            item_random_property: reader.read_u32_le()?,
            roll_number: reader.read_u8()?,
            vote: reader.read_u8()?,
            auto_pass: reader.read_u8()?,
        })
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        35
    }

    /// Encodes fields in native/AzerothCore order.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.creature.value())?;
        writer.write_u32_le(self.loot_slot)?;
        writer.write_u64_le(self.player.value())?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_random_suffix)?;
        writer.write_u32_le(self.item_random_property)?;
        writer.write_u8(self.roll_number)?;
        writer.write_u8(self.vote)?;
        writer.write_u8(self.auto_pass)?;
        Ok(writer.finish())
    }
}
