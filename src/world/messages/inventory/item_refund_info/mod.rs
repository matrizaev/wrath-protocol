//! Wire message `CMSG_ITEM_REFUND_INFO` (C→S, opcode `0x04B3`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Requests refund details for one item (`CMSG_ITEM_REFUND_INFO`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgItemRefundInfo {
    /// Full item GUID.
    pub item_guid: Guid,
}

impl CmsgItemRefundInfo {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x04B3;

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            item_guid: Guid::new(reader.read_u64_le()?),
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
