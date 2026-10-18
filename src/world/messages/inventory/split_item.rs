//! Wire message `CMSG_SPLIT_ITEM` (C→S, opcode `0x010E`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Split an item stack (`CMSG_SPLIT_ITEM`, C→S, opcode `0x010E`). The count is
/// raw u32 on wire; sender-side 1..=255 checks are application behavior.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSplitItem {
    /// Raw source-bag octet.
    pub source_bag: u8,
    /// Raw source-slot octet.
    pub source_slot: u8,
    /// Raw destination-bag octet.
    pub destination_bag: u8,
    /// Raw destination-slot octet.
    pub destination_slot: u8,
    /// Raw u32 stack amount.
    pub amount: u32,
}

impl CmsgSplitItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x010E;

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            source_bag: reader.read_u8()?,
            source_slot: reader.read_u8()?,
            destination_bag: reader.read_u8()?,
            destination_slot: reader.read_u8()?,
            amount: reader.read_u32_le()?,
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
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u8(self.source_bag)?;
        writer.write_u8(self.source_slot)?;
        writer.write_u8(self.destination_bag)?;
        writer.write_u8(self.destination_slot)?;
        writer.write_u32_le(self.amount)?;
        Ok(writer.finish())
    }
}
