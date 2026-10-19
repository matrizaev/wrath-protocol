//! Wire message: `CMSG_LIST_INVENTORY` (C→S, opcode `0x019E`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Vendor inventory query (`CMSG_LIST_INVENTORY`, C→S, opcode `0x019E`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgListInventory {
    /// Full vendor GUID.
    vendor_guid: Guid,
}

impl CmsgListInventory {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x019E;

    /// Creates a request for the given vendor.
    pub const fn new(vendor_guid: Guid) -> Self {
        Self { vendor_guid }
    }

    /// Returns vendor's full GUID.
    pub const fn vendor_guid(&self) -> Guid {
        self.vendor_guid
    }

    /// Decodes one complete 8-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_full(&mut reader)?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        Ok(writer.finish())
    }
}
