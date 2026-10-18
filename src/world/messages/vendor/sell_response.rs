//! Wire message: `SMSG_SELL_ITEM` (S→C, opcode `0x01A1`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Item sale result (`SMSG_SELL_ITEM`, S→C, opcode `0x01A1`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSellItem {
    /// Full vendor GUID.
    pub vendor_guid: Guid,
    /// Full item GUID.
    pub item_guid: Guid,
    /// Raw result octet.
    pub result: u8,
}

impl SmsgSellItem {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01A1;

    /// Decodes one complete 17-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self {
            vendor_guid: Guid::read_full(&mut reader)?,
            item_guid: Guid::read_full(&mut reader)?,
            result: reader.read_u8()?,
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
        Ok(17)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(17)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u64_le(self.item_guid.value())?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}
