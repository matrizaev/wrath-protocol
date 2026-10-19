//! Wire message: `CMSG_BUY_ITEM_IN_SLOT` (C→S, opcode `0x01A3`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Vendor purchase into a specified inventory slot (`CMSG_BUY_ITEM_IN_SLOT`, C→S, opcode `0x01A3`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBuyItemInSlot {
    /// Full vendor GUID.
    vendor_guid: Guid,
    /// Raw item identifier.
    item_id: u32,
    /// Raw vendor slot.
    vendor_slot: u32,
    /// Full destination bag GUID.
    bag_guid: Guid,
    /// Raw destination bag slot octet.
    bag_slot: u8,
    /// Raw requested amount.
    amount: u32,
}

impl CmsgBuyItemInSlot {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01A3;

    /// Creates a purchase request for the specified destination slot.
    pub const fn new(
        vendor_guid: Guid,
        item_id: u32,
        vendor_slot: u32,
        bag_guid: Guid,
        bag_slot: u8,
        amount: u32,
    ) -> Self {
        Self {
            vendor_guid,
            item_id,
            vendor_slot,
            bag_guid,
            bag_slot,
            amount,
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
    pub const fn vendor_slot(&self) -> u32 {
        self.vendor_slot
    }

    /// Returns destination bag's full GUID.
    pub const fn bag_guid(&self) -> Guid {
        self.bag_guid
    }

    /// Returns destination bag slot octet.
    #[must_use]
    pub const fn bag_slot(&self) -> u8 {
        self.bag_slot
    }

    /// Returns raw requested amount.
    #[must_use]
    pub const fn amount(&self) -> u32 {
        self.amount
    }

    /// Decodes one complete 29-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(
            Guid::read_full(&mut reader)?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            Guid::read_full(&mut reader)?,
            reader.read_u8()?,
            reader.read_u32_le()?,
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
        Ok(29)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(29)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.vendor_slot)?;
        writer.write_u64_le(self.bag_guid.value())?;
        writer.write_u8(self.bag_slot)?;
        writer.write_u32_le(self.amount)?;
        Ok(writer.finish())
    }
}
