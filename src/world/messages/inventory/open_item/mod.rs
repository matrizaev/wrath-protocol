//! Wire message `CMSG_OPEN_ITEM` (C→S, opcode `0x00AC`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Opens an item (`CMSG_OPEN_ITEM`, C→S, opcode `0x00AC`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgOpenItem {
    /// Raw bag-index octet.
    pub bag_index: u8,
    /// Raw slot octet.
    pub slot: u8,
}

impl CmsgOpenItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x00AC;

    /// Decodes one complete two-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            bag_index: reader.read_u8()?,
            slot: reader.read_u8()?,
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
        writer.write_u8(self.bag_index)?;
        writer.write_u8(self.slot)?;
        Ok(writer.finish())
    }
}
