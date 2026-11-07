//! Wire message `SMSG_ITEM_COOLDOWN` (S→C, opcode `0x00B0`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Reports item cooldown metadata (`SMSG_ITEM_COOLDOWN`, S→C, opcode `0x00B0`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemCooldown {
    /// Full u64 item GUID.
    pub item_guid: Guid,
    /// Raw spell ID.
    pub spell_id: u32,
}

impl SmsgItemCooldown {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x00B0;

    /// Decodes one complete twelve-byte body.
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
            spell_id: reader.read_u32_le()?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(12)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.item_guid.value())?;
        writer.write_u32_le(self.spell_id)?;
        Ok(writer.finish())
    }
}
