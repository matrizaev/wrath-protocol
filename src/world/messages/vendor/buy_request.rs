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
    vendor_guid: Guid,
    /// Raw item identifier.
    item_id: u32,
    /// Raw vendor slot.
    slot: u32,
    /// Raw requested amount.
    amount: u32,
    /// Preserved unknown octet.
    unknown: u8,
}

impl CmsgBuyItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01A2;

    /// Creates a purchase request, preserving raw scalar fields.
    pub const fn new(vendor_guid: Guid, item_id: u32, slot: u32, amount: u32, unknown: u8) -> Self {
        Self {
            vendor_guid,
            item_id,
            slot,
            amount,
            unknown,
        }
    }

    /// Returns vendor's full GUID.
    pub const fn vendor_guid(&self) -> Guid {
        self.vendor_guid
    }

    /// Returns raw item ID.
    #[must_use]
    pub const fn item_id(&self) -> u32 {
        self.item_id
    }

    /// Returns raw vendor slot.
    #[must_use]
    pub const fn slot(&self) -> u32 {
        self.slot
    }

    /// Returns raw requested amount.
    #[must_use]
    pub const fn amount(&self) -> u32 {
        self.amount
    }

    /// Returns preserved unknown octet.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }

    /// Decodes one complete 21-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(
            Guid::read_full(&mut reader)?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            reader.read_u8()?,
        );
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
