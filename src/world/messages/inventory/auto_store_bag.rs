//! Wire message `CMSG_AUTOSTORE_BAG_ITEM` (C→S, opcode `0x010B`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Move a bag item into another bag (`CMSG_AUTOSTORE_BAG_ITEM`, C→S, opcode
/// `0x010B`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAutoStoreBagItem {
    /// Raw source-bag octet.
    pub source_bag: u8,
    /// Raw source-slot octet.
    pub source_slot: u8,
    /// Raw destination-bag octet.
    pub destination_bag: u8,
}

impl CmsgAutoStoreBagItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x010B;

    /// Decodes one complete three-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            source_bag: reader.read_u8()?,
            source_slot: reader.read_u8()?,
            destination_bag: reader.read_u8()?,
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
        Ok(3)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(3)?;
        writer.write_u8(self.source_bag)?;
        writer.write_u8(self.source_slot)?;
        writer.write_u8(self.destination_bag)?;
        Ok(writer.finish())
    }
}
