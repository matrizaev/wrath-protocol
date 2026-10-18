//! Wire message: `CMSG_BUY_ITEM` (C→S, opcode `0x01A2`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Vendor purchase request (`CMSG_BUY_ITEM`, C→S, opcode `0x01A2`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBuyItem {
    /// Full vendor GUID.
    pub vendor_guid: Guid,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw vendor slot.
    pub slot: u32,
    /// Raw requested amount.
    pub amount: u32,
    /// Preserved unknown octet.
    pub unknown: u8,
}

impl CmsgBuyItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x01A2;

    /// Decodes one complete 21-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self {
            vendor_guid: Guid::read_full(&mut reader)?,
            item_id: reader.read_u32_le()?,
            slot: reader.read_u32_le()?,
            amount: reader.read_u32_le()?,
            unknown: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(21)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(21)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.slot)?;
        writer.write_u32_le(self.amount)?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}
