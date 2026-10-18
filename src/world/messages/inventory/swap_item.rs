//! Wire message `CMSG_SWAP_ITEM` (C→S, opcode `0x010C`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Swap items between bag positions (`CMSG_SWAP_ITEM`, C→S, opcode `0x010C`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSwapItem {
    /// Raw destination-bag octet.
    pub destination_bag: u8,
    /// Raw destination-slot octet.
    pub destination_slot: u8,
    /// Raw source-bag octet.
    pub source_bag: u8,
    /// Raw source-slot octet.
    pub source_slot: u8,
}

impl CmsgSwapItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x010C;

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            destination_bag: reader.read_u8()?,
            destination_slot: reader.read_u8()?,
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
        Ok(4)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u8(self.destination_bag)?;
        writer.write_u8(self.destination_slot)?;
        writer.write_u8(self.source_bag)?;
        writer.write_u8(self.source_slot)?;
        Ok(writer.finish())
    }
}
