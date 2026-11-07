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
    vendor_guid: Guid,
    /// Full item GUID.
    item_guid: Guid,
    /// Raw result octet.
    result: u8,
}

impl SmsgSellItem {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01A1;

    /// Creates a sale result while preserving raw result octet.
    pub const fn new(vendor_guid: Guid, item_guid: Guid, result: u8) -> Self {
        Self {
            vendor_guid,
            item_guid,
            result,
        }
    }

    /// Returns vendor's full GUID.
    pub const fn vendor_guid(&self) -> Guid {
        self.vendor_guid
    }

    /// Returns item's full GUID.
    pub const fn item_guid(&self) -> Guid {
        self.item_guid
    }

    /// Returns raw result octet.
    #[must_use]
    pub const fn result(&self) -> u8 {
        self.result
    }

    /// Decodes one complete 17-byte body.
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
            Guid::read_full(reader)?,
            reader.read_u8()?,
        ))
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
