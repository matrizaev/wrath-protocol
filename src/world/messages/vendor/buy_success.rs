//! Wire message: `SMSG_BUY_ITEM` (S→C, opcode `0x01A4`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Successful vendor purchase notification (`SMSG_BUY_ITEM`, S→C, opcode `0x01A4`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBuyItem {
    /// Full vendor GUID.
    pub vendor_guid: Guid,
    /// Raw vendor slot.
    pub vendor_slot: u32,
    /// Raw amount for sale.
    pub amount_for_sale: u32,
    /// Raw amount bought.
    pub amount_bought: u32,
}

impl SmsgBuyItem {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01A4;

    /// Decodes one complete 20-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self {
            vendor_guid: Guid::read_full(&mut reader)?,
            vendor_slot: reader.read_u32_le()?,
            amount_for_sale: reader.read_u32_le()?,
            amount_bought: reader.read_u32_le()?,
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
        Ok(20)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(20)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u32_le(self.vendor_slot)?;
        writer.write_u32_le(self.amount_for_sale)?;
        writer.write_u32_le(self.amount_bought)?;
        Ok(writer.finish())
    }
}
