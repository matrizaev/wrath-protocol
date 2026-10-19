//! Wire message: `CMSG_BUYBACK_ITEM` (C→S, opcode `0x0290`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Vendor buyback request (`CMSG_BUYBACK_ITEM`, C→S, opcode `0x0290`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBuybackItem {
    /// Full vendor GUID.
    vendor_guid: Guid,
    /// Raw buyback slot.
    slot: u32,
}

impl CmsgBuybackItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0290;

    /// Creates buyback request, preserving raw slot value.
    pub const fn new(vendor_guid: Guid, slot: u32) -> Self {
        Self { vendor_guid, slot }
    }

    /// Returns vendor's full GUID.
    pub const fn vendor_guid(&self) -> Guid {
        self.vendor_guid
    }

    /// Returns raw buyback slot.
    #[must_use]
    pub const fn slot(&self) -> u32 {
        self.slot
    }

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_full(&mut reader)?, reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(12)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u32_le(self.slot)?;
        Ok(writer.finish())
    }
}
