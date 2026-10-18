//! Wire message `CMSG_AUTOEQUIP_ITEM` (C→S, opcode `0x010A`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Cursor item auto-equip request (`CMSG_AUTOEQUIP_ITEM`, C→S, opcode
/// `0x010A`). Body is source bag u8 followed by source slot u8.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAutoEquipItem {
    /// Raw source-bag octet.
    pub source_bag: u8,
    /// Raw source-slot octet.
    pub source_slot: u8,
}

impl CmsgAutoEquipItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x010A;

    /// Decodes one complete two-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            source_bag: reader.read_u8()?,
            source_slot: reader.read_u8()?,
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
        Ok(2)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(2)?;
        writer.write_u8(self.source_bag)?;
        writer.write_u8(self.source_slot)?;
        Ok(writer.finish())
    }
}
