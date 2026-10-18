//! Wire message `CMSG_AUTOEQUIP_ITEM_SLOT` (C→S, opcode `0x010F`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Equip an item GUID into a destination slot (`CMSG_AUTOEQUIP_ITEM_SLOT`,
/// C→S, opcode `0x010F`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAutoEquipItemSlot {
    /// Full u64 item GUID.
    pub item_guid: Guid,
    /// Raw destination-slot octet.
    pub destination_slot: u8,
}

impl CmsgAutoEquipItemSlot {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x010F;

    /// Decodes one complete nine-byte body.
    ///
    /// # Errors
    /// Returns typed truncation, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            item_guid: Guid::read_full(&mut reader)?,
            destination_slot: reader.read_u8()?,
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
        Ok(9)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.item_guid.value())?;
        writer.write_u8(self.destination_slot)?;
        Ok(writer.finish())
    }
}
