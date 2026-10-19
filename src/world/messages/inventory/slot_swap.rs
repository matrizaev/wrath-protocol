//! Wire message `CMSG_SWAP_INV_ITEM` (C→S, opcode `0x010D`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Swap equipment slots (`CMSG_SWAP_INV_ITEM`, C→S, opcode `0x010D`). Both
/// octets remain raw; this codec does not restrict them to catalogued slots.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSwapInvItem {
    /// Raw destination-slot octet, first on wire in build 12340.
    pub destination_slot: u8,
    /// Raw source-slot octet, second on wire in build 12340.
    pub source_slot: u8,
}

impl CmsgSwapInvItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x010D;

    /// Decodes one complete two-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            destination_slot: reader.read_u8()?,
            source_slot: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(2)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(2)?;
        writer.write_u8(self.destination_slot)?;
        writer.write_u8(self.source_slot)?;
        Ok(writer.finish())
    }
}
