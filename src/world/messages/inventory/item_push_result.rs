//! Wire message `SMSG_ITEM_PUSH_RESULT` (S→C, opcode `0x0166`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Item-push notification (`SMSG_ITEM_PUSH_RESULT`, S→C, opcode `0x0166`).
/// Enum-like u32 fields stay raw so unknown catalog values survive.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemPushResult {
    /// Full player GUID.
    pub player_guid: Guid,
    /// Raw item-source u32.
    pub source: u32,
    /// Raw creation-type u32.
    pub creation_type: u32,
    /// Raw chat-alert u32.
    pub alert_chat: u32,
    /// Raw bag-slot octet.
    pub bag_slot: u8,
    /// Raw item-slot u32, including sentinel values.
    pub item_slot: u32,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw item suffix factor.
    pub item_suffix_factor: u32,
    /// Raw random-property identifier.
    pub item_random_property_id: u32,
    /// Raw pushed item count.
    pub item_count: u32,
    /// Raw resulting inventory count.
    pub item_count_in_inventory: u32,
}

impl SmsgItemPushResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0166;

    /// Decodes one complete 45-byte body.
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
            player_guid: Guid::read_full(reader)?,
            source: reader.read_u32_le()?,
            creation_type: reader.read_u32_le()?,
            alert_chat: reader.read_u32_le()?,
            bag_slot: reader.read_u8()?,
            item_slot: reader.read_u32_le()?,
            item_id: reader.read_u32_le()?,
            item_suffix_factor: reader.read_u32_le()?,
            item_random_property_id: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
            item_count_in_inventory: reader.read_u32_le()?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(45)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(45)?;
        writer.write_u64_le(self.player_guid.value())?;
        writer.write_u32_le(self.source)?;
        writer.write_u32_le(self.creation_type)?;
        writer.write_u32_le(self.alert_chat)?;
        writer.write_u8(self.bag_slot)?;
        writer.write_u32_le(self.item_slot)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_suffix_factor)?;
        writer.write_u32_le(self.item_random_property_id)?;
        writer.write_u32_le(self.item_count)?;
        writer.write_u32_le(self.item_count_in_inventory)?;
        Ok(writer.finish())
    }
}
