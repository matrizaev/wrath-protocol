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
    vendor_guid: Guid,
    /// Raw vendor slot.
    vendor_slot: u32,
    /// Raw amount for sale.
    amount_for_sale: u32,
    /// Raw amount bought.
    amount_bought: u32,
}

impl SmsgBuyItem {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01A4;

    /// Creates successful purchase notification with raw count fields.
    pub const fn new(
        vendor_guid: Guid,
        vendor_slot: u32,
        amount_for_sale: u32,
        amount_bought: u32,
    ) -> Self {
        Self {
            vendor_guid,
            vendor_slot,
            amount_for_sale,
            amount_bought,
        }
    }

    /// Returns vendor's full GUID.
    pub const fn vendor_guid(&self) -> Guid {
        self.vendor_guid
    }

    /// Returns raw vendor slot.
    #[must_use]
    pub const fn vendor_slot(&self) -> u32 {
        self.vendor_slot
    }

    /// Returns raw amount for sale.
    #[must_use]
    pub const fn amount_for_sale(&self) -> u32 {
        self.amount_for_sale
    }

    /// Returns raw amount bought.
    #[must_use]
    pub const fn amount_bought(&self) -> u32 {
        self.amount_bought
    }

    /// Decodes one complete 20-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, VendorError> {
        Ok(Self::new(
            Guid::read_full(reader)?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
        ))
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
