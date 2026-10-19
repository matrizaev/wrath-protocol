//! Wire message `CMSG_EQUIPMENT_SET_SAVE` (C→S, opcode `0x04BD`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const EQUIPMENT_SLOT_COUNT: usize = 19;
const MIN_EQUIPMENT_SLOT_BYTES: usize = EQUIPMENT_SLOT_COUNT;
const MIN_ICON_AND_EQUIPMENT_BYTES: usize = 20;

/// Client-to-server equipment-set save request.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgEquipmentSetSave {
    /// Packed equipment-set GUID.
    pub guid: Guid,
    /// Raw set index word.
    pub index: u32,
    /// Raw name bytes, excluding wire NUL.
    pub name: WireCString,
    /// Raw icon-name bytes, excluding wire NUL.
    pub icon_name: WireCString,
    /// Exactly 19 packed equipment GUIDs.
    pub equipment: [Guid; EQUIPMENT_SLOT_COUNT],
}

impl CmsgEquipmentSetSave {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x04BD;

    /// Constructs a save request without application-level index or string limits.
    pub const fn new(
        guid: Guid,
        index: u32,
        name: WireCString,
        icon_name: WireCString,
        equipment: [Guid; EQUIPMENT_SLOT_COUNT],
    ) -> Self {
        Self {
            guid,
            index,
            name,
            icon_name,
            equipment,
        }
    }

    /// Decodes one complete body.
    ///
    /// Wire order is packed set GUID, u32 index, two NUL-terminated raw-byte
    /// strings, and exactly 19 packed equipment GUIDs. Native client writer
    /// imposes no string-length limit; the input slice bounds each scan, and
    /// minimum suffix feasibility is checked before copying either string.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, size, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_packed(&mut reader)?;
        let index = reader.read_u32_le()?;
        let name_bytes = reader.c_string()?;
        reader.require_remaining(MIN_ICON_AND_EQUIPMENT_BYTES)?;
        let icon_name_bytes = reader.c_string()?;
        reader.require_remaining(MIN_EQUIPMENT_SLOT_BYTES)?;
        let equipment = [
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
            Guid::read_packed(&mut reader)?,
        ];
        reader.finish()?;
        let name = WireCString::try_from_bytes(name_bytes)?;
        let icon_name = WireCString::try_from_bytes(icon_name_bytes)?;
        Ok(Self::new(guid, index, name, icon_name, equipment))
    }

    /// Returns the exact encoded body length.
    ///
    /// # Errors
    /// Returns a typed checked-size error.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        let mut length = self.guid.encoded_packed_len();
        length = checked_add(length, 4, "equipment-set index")?;
        length = checked_add(length, self.name.encoded_nul_len()?, "equipment-set name")?;
        length = checked_add(
            length,
            self.icon_name.encoded_nul_len()?,
            "equipment-set icon name",
        )?;
        for guid in self.equipment {
            length = checked_add(length, guid.encoded_packed_len(), "equipment slot GUID")?;
        }
        Ok(length)
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns typed checked-size or output-allocation errors. No partial buffer
    /// escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.index)?;
        self.name.write_terminated(&mut writer)?;
        self.icon_name.write_terminated(&mut writer)?;
        for guid in self.equipment {
            guid.write_packed(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn checked_add(left: usize, right: usize, field: &'static str) -> Result<usize, InventoryError> {
    left.checked_add(right)
        .ok_or(InventoryError::LengthOverflow { field })
}
