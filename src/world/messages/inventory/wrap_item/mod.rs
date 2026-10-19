//! Wire message `CMSG_WRAP_ITEM` (C→S, opcode `0x01D3`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Wraps an item using another inventory item (`CMSG_WRAP_ITEM`, C→S).
///
/// Body contains four raw u8 fields in gift-bag, gift-slot, item-bag,
/// item-slot order. Slot and bag eligibility remain caller-owned policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgWrapItem {
    /// Raw gift bag index.
    pub gift_bag_index: u8,
    /// Raw gift slot.
    pub gift_slot: u8,
    /// Raw item bag index.
    pub item_bag_index: u8,
    /// Raw item slot.
    pub item_slot: u8,
}

impl CmsgWrapItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x01D3;

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            gift_bag_index: reader.read_u8()?,
            gift_slot: reader.read_u8()?,
            item_bag_index: reader.read_u8()?,
            item_slot: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(4)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u8(self.gift_bag_index)?;
        writer.write_u8(self.gift_slot)?;
        writer.write_u8(self.item_bag_index)?;
        writer.write_u8(self.item_slot)?;
        Ok(writer.finish())
    }
}
