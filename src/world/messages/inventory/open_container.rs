//! Wire message `SMSG_OPEN_CONTAINER` (S→C, opcode `0x0113`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Opens a container (`SMSG_OPEN_CONTAINER`, S→C, opcode `0x0113`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgOpenContainer {
    /// Full u64 container GUID.
    pub container_guid: Guid,
}

impl SmsgOpenContainer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0113;

    /// Decodes one complete eight-byte body.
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
            container_guid: Guid::read_full(reader)?,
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

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.container_guid.value())?;
        Ok(writer.finish())
    }
}
