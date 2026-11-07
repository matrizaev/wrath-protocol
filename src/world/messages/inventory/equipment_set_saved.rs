//! Wire message `SMSG_EQUIPMENT_SET_SAVED` (S→C, opcode `0x0137`).

use super::InventoryError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Acknowledges saving an equipment set (`SMSG_EQUIPMENT_SET_SAVED`, S→C,
/// opcode `0x0137`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEquipmentSetSaved {
    /// Equipment-set index, as sent by the client.
    pub index: u32,
    /// Equipment-set GUID, mask-prefixed on the wire.
    pub guid: Guid,
}

impl SmsgEquipmentSetSaved {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0137;

    /// Decodes one complete body: u32 index followed by a packed GUID.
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
            index: reader.read_u32_le()?,
            guid: Guid::read_packed(reader)?,
        })
    }

    /// Returns canonical body length.
    ///
    /// # Errors
    /// Returns a checked length-overflow error.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        4_usize
            .checked_add(self.guid.encoded_packed_len())
            .ok_or(WriteError::LengthOverflow {
                field: "equipment-set-saved body",
            })
            .map_err(Into::into)
    }

    /// Encodes the body without opcode or frame header, using canonical packed
    /// GUID bytes.
    ///
    /// # Errors
    /// Returns allocation, primitive, or writing errors; no partial buffer
    /// escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.index)?;
        self.guid.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
