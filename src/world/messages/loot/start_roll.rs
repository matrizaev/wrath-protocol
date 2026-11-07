//! Wire message: `SMSG_LOOT_START_ROLL` (S→C, opcode `0x02A1`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Start-roll notification, including native `item_count` word.
///
/// Body is 37 bytes: full GUID, seven little-endian u32 words, then raw flags.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootStartRoll {
    /// Full loot-source GUID.
    pub creature: Guid,
    /// Raw map identifier; no closed map catalog is imposed.
    pub map_id: u32,
    /// Raw loot-slot word.
    pub loot_slot: u32,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw random-suffix word.
    pub item_random_suffix: u32,
    /// Raw random-property word.
    pub item_random_property: u32,
    /// Raw item-count word omitted by pinned `wow_messages` declaration.
    pub item_count: u32,
    /// Raw countdown milliseconds.
    pub countdown_ms: u32,
    /// Raw roll-flags bitmask, retaining unknown bits.
    pub flags: u8,
}

impl SmsgLootStartRoll {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02A1;

    /// Decodes one complete native 37-byte body.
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
            map_id: reader.read_u32_le()?,
            loot_slot: reader.read_u32_le()?,
            item_id: reader.read_u32_le()?,
            item_random_suffix: reader.read_u32_le()?,
            item_random_property: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
            countdown_ms: reader.read_u32_le()?,
            flags: reader.read_u8()?,
        })
    }

    /// Returns native body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        37
    }

    /// Encodes all fields in native/AzerothCore order.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.creature.value())?;
        writer.write_u32_le(self.map_id)?;
        writer.write_u32_le(self.loot_slot)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_random_suffix)?;
        writer.write_u32_le(self.item_random_property)?;
        writer.write_u32_le(self.item_count)?;
        writer.write_u32_le(self.countdown_ms)?;
        writer.write_u8(self.flags)?;
        Ok(writer.finish())
    }
}
