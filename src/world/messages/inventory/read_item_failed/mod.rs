//! Wire message `SMSG_READ_ITEM_FAILED` (S→C, opcode `0x00AF`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Reports failure to read an item page (`SMSG_READ_ITEM_FAILED`, S→C, opcode `0x00AF`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgReadItemFailed {
    /// Full u64 item GUID.
    pub item_guid: Guid,
}

impl SmsgReadItemFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x00AF;

    /// Decodes one complete eight-byte GUID body.
    ///
    /// The pinned `AzerothCore` writer and `wow_messages` codec emit only the GUID.
    /// The native reader also attempts a byte read after it, but passes an
    /// alias of its datastore-pointer argument as the output and ignores the
    /// read result; that unreliable value does not establish another field.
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
            item_guid: Guid::read_full(reader)?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(8)
    }

    /// Encodes the full GUID without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.item_guid.value())?;
        Ok(writer.finish())
    }
}
