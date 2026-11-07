//! Wire message: `SMSG_LOOT_ROLL_WON` (S→C, opcode `0x029F`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Loot-roll winner notification with raw vote and roll values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootRollWon {
    /// Full loot-source GUID.
    pub looted_target: Guid,
    /// Raw loot-slot word.
    pub loot_slot: u32,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw random-suffix word.
    pub item_random_suffix: u32,
    /// Raw random-property word.
    pub item_random_property: u32,
    /// Full winning-player GUID.
    pub winning_player: Guid,
    /// Raw winning-roll byte.
    pub winning_roll: u8,
    /// Raw vote byte; unknown values are retained.
    pub vote: u8,
}

impl SmsgLootRollWon {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x029F;

    /// Decodes one complete 34-byte body.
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
            looted_target: Guid::read_full(reader)?,
            loot_slot: reader.read_u32_le()?,
            item_id: reader.read_u32_le()?,
            item_random_suffix: reader.read_u32_le()?,
            item_random_property: reader.read_u32_le()?,
            winning_player: Guid::read_full(reader)?,
            winning_roll: reader.read_u8()?,
            vote: reader.read_u8()?,
        })
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        34
    }

    /// Encodes values without constraining roll/vote catalogs.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.looted_target.value())?;
        writer.write_u32_le(self.loot_slot)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_random_suffix)?;
        writer.write_u32_le(self.item_random_property)?;
        writer.write_u64_le(self.winning_player.value())?;
        writer.write_u8(self.winning_roll)?;
        writer.write_u8(self.vote)?;
        Ok(writer.finish())
    }
}
