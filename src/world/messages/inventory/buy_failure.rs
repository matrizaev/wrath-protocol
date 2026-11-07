//! Wire message `SMSG_BUY_FAILED` (S→C, opcode `0x01A5`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Vendor purchase failure (`SMSG_BUY_FAILED`, S→C, opcode `0x01A5`).
/// Build-12340 body is exactly GUID, item u32, result u8; emulator-only
/// conditional u32 parameters are not included.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBuyFailed {
    /// Full vendor GUID.
    pub vendor_guid: Guid,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw buy-result octet.
    pub result: u8,
}

impl SmsgBuyFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01A5;

    /// Decodes one complete 13-byte body.
    ///
    /// # Errors
    /// Returns typed truncation, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        Ok(Self {
            vendor_guid: Guid::read_full(reader)?,
            item_id: reader.read_u32_le()?,
            result: reader.read_u8()?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(13)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(13)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}
