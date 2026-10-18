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
    pub vendor_guid: Guid,
    /// Raw buyback slot.
    pub slot: u32,
}

impl CmsgBuybackItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0290;

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self {
            vendor_guid: Guid::read_full(&mut reader)?,
            slot: reader.read_u32_le()?,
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
