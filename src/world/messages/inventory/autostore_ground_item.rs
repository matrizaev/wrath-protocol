//! Wire message `CMSG_AUTOSTORE_GROUND_ITEM` (C→S, opcode `0x0107`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Request pickup of a ground item (`CMSG_AUTOSTORE_GROUND_ITEM`, C→S,
/// opcode `0x0107`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAutoStoreGroundItem {
    /// Full u64 item GUID.
    pub item_guid: Guid,
}

impl CmsgAutoStoreGroundItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0107;

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            item_guid: Guid::read_full(&mut reader)?,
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
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.item_guid.value())?;
        Ok(writer.finish())
    }
}
