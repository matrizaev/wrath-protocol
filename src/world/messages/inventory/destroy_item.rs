//! Wire message `CMSG_DESTROYITEM` (C→S, opcode `0x0111`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Destroy-item request (`CMSG_DESTROYITEM`, C→S, opcode `0x0111`). Six u8
/// fields; final four raw octets remain separate despite native sender grouping.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDestroyItem {
    /// Raw bag octet.
    pub bag: u8,
    /// Raw slot octet.
    pub slot: u8,
    /// Raw amount octet.
    pub amount: u8,
    /// Raw first opaque octet.
    pub unknown1: u8,
    /// Raw second opaque octet.
    pub unknown2: u8,
    /// Raw third opaque octet.
    pub unknown3: u8,
}

impl CmsgDestroyItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0111;

    /// Decodes one complete six-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            bag: reader.read_u8()?,
            slot: reader.read_u8()?,
            amount: reader.read_u8()?,
            unknown1: reader.read_u8()?,
            unknown2: reader.read_u8()?,
            unknown3: reader.read_u8()?,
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
        Ok(6)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(6)?;
        writer.write_u8(self.bag)?;
        writer.write_u8(self.slot)?;
        writer.write_u8(self.amount)?;
        writer.write_u8(self.unknown1)?;
        writer.write_u8(self.unknown2)?;
        writer.write_u8(self.unknown3)?;
        Ok(writer.finish())
    }
}
