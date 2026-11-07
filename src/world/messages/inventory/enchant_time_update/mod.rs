//! Wire message `SMSG_ITEM_ENCHANT_TIME_UPDATE` (S→C, opcode `0x01EB`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Updates item enchant duration (`SMSG_ITEM_ENCHANT_TIME_UPDATE`, opcode `0x01EB`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemEnchantTimeUpdate {
    /// Full u64 item GUID.
    pub item_guid: Guid,
    /// Raw u32 enchantment slot.
    pub slot: u32,
    /// Raw u32 duration.
    pub duration: u32,
    /// Full u64 player GUID.
    pub player_guid: Guid,
}

impl SmsgItemEnchantTimeUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01EB;

    /// Decodes one complete 24-byte body.
    ///
    /// # Errors
    /// Returns typed truncation, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        Ok(Self {
            item_guid: Guid::read_full(reader)?,
            slot: reader.read_u32_le()?,
            duration: reader.read_u32_le()?,
            player_guid: Guid::read_full(reader)?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(24)
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(24)?;
        writer.write_u64_le(self.item_guid.value())?;
        writer.write_u32_le(self.slot)?;
        writer.write_u32_le(self.duration)?;
        writer.write_u64_le(self.player_guid.value())?;
        Ok(writer.finish())
    }
}
