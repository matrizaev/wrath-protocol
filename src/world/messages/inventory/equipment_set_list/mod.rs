//! Wire message `SMSG_EQUIPMENT_SET_LIST` (S→C, opcode `0x04BC`).

use super::InventoryError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const EQUIPMENT_SLOT_COUNT: usize = 19;
const MIN_EQUIPMENT_SET_BODY_LEN: usize = 26;

/// Native-bounded equipment-set name bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct EquipmentSetName {
    value: WireCString,
}

impl EquipmentSetName {
    /// Maximum content bytes in native 128-byte wire field.
    pub const MAX_CONTENT_LEN: usize = 127;
    /// Maximum wire bytes, including required NUL terminator.
    pub const MAX_WIRE_LEN: usize = 128;

    /// Constructs a name from raw non-NUL bytes.
    ///
    /// # Errors
    /// Returns a typed error if content exceeds native field capacity.
    pub fn try_new(value: WireCString) -> Result<Self, InventoryError> {
        validate_equipment_set_string("name", value.as_bytes().len(), Self::MAX_CONTENT_LEN)?;
        Ok(Self { value })
    }

    /// Borrows name content without its wire NUL terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.value.as_bytes()
    }

    fn encoded_len(&self) -> Result<usize, InventoryError> {
        self.value
            .as_bytes()
            .len()
            .checked_add(1)
            .ok_or(InventoryError::LengthOverflow {
                field: "equipment set name",
            })
    }

    fn write(&self, writer: &mut Writer) -> Result<(), InventoryError> {
        self.value.write_terminated(writer)?;
        Ok(())
    }
}

/// Native-bounded equipment-set icon-name bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct EquipmentSetIconName {
    value: WireCString,
}

impl EquipmentSetIconName {
    /// Maximum content bytes in native 256-byte wire field.
    pub const MAX_CONTENT_LEN: usize = 255;
    /// Maximum wire bytes, including required NUL terminator.
    pub const MAX_WIRE_LEN: usize = 256;

    /// Constructs an icon name from raw non-NUL bytes.
    ///
    /// # Errors
    /// Returns a typed error if content exceeds native field capacity.
    pub fn try_new(value: WireCString) -> Result<Self, InventoryError> {
        validate_equipment_set_string("icon name", value.as_bytes().len(), Self::MAX_CONTENT_LEN)?;
        Ok(Self { value })
    }

    /// Borrows icon-name content without its wire NUL terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.value.as_bytes()
    }

    fn encoded_len(&self) -> Result<usize, InventoryError> {
        self.value
            .as_bytes()
            .len()
            .checked_add(1)
            .ok_or(InventoryError::LengthOverflow {
                field: "equipment set icon name",
            })
    }

    fn write(&self, writer: &mut Writer) -> Result<(), InventoryError> {
        self.value.write_terminated(writer)?;
        Ok(())
    }
}

/// One equipment-set record in `SMSG_EQUIPMENT_SET_LIST`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct EquipmentSetListItem {
    /// Packed set GUID.
    pub guid: Guid,
    /// Raw set index word.
    pub index: u32,
    /// Bounded raw set name.
    pub name: EquipmentSetName,
    /// Bounded raw icon name.
    pub icon_name: EquipmentSetIconName,
    /// Exactly 19 packed equipment GUIDs.
    pub equipment: [Guid; EQUIPMENT_SLOT_COUNT],
}

impl EquipmentSetListItem {
    /// Constructs one fixed-19-slot record.
    pub const fn new(
        guid: Guid,
        index: u32,
        name: EquipmentSetName,
        icon_name: EquipmentSetIconName,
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

    fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        let mut length = self.guid.encoded_packed_len();
        length = checked_add(length, 4, "equipment set index")?;
        length = checked_add(length, self.name.encoded_len()?, "equipment set name")?;
        length = checked_add(
            length,
            self.icon_name.encoded_len()?,
            "equipment set icon name",
        )?;
        for guid in self.equipment {
            length = checked_add(length, guid.encoded_packed_len(), "equipment slot GUID")?;
        }
        Ok(length)
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        let guid = Guid::read_packed(reader)?;
        let index = reader.read_u32_le()?;
        let name_bytes = reader.c_string_with_wire_limit(EquipmentSetName::MAX_WIRE_LEN)?;
        let name = EquipmentSetName::try_new(WireCString::try_from_bytes(name_bytes)?)?;
        let icon_bytes = reader.c_string_with_wire_limit(EquipmentSetIconName::MAX_WIRE_LEN)?;
        let icon_name = EquipmentSetIconName::try_new(WireCString::try_from_bytes(icon_bytes)?)?;
        let equipment = [
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
        ];
        Ok(Self::new(guid, index, name, icon_name, equipment))
    }

    fn write(&self, writer: &mut Writer) -> Result<(), InventoryError> {
        self.guid.write_packed(writer)?;
        writer.write_u32_le(self.index)?;
        self.name.write(writer)?;
        self.icon_name.write(writer)?;
        for guid in self.equipment {
            guid.write_packed(writer)?;
        }
        Ok(())
    }
}

/// Complete server-to-client equipment-set list.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEquipmentSetList {
    equipment_sets: Vec<EquipmentSetListItem>,
}

impl SmsgEquipmentSetList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04BC;

    /// Constructs a list whose count and encoded length fit native u32 fields.
    ///
    /// # Errors
    /// Returns checked count or body-size overflow errors.
    pub fn try_new(equipment_sets: Vec<EquipmentSetListItem>) -> Result<Self, InventoryError> {
        let value = Self { equipment_sets };
        let _ = value.encoded_body_len()?;
        Ok(value)
    }

    /// Borrows equipment-set records in wire order.
    #[must_use]
    pub fn equipment_sets(&self) -> &[EquipmentSetListItem] {
        &self.equipment_sets
    }

    /// Decodes one complete body with u32 count and packed-GUID records.
    ///
    /// Each record is a packed GUID, u32 index, NUL-terminated name and icon
    /// name (maximum wire widths 128 and 256 bytes), then exactly 19 packed
    /// GUIDs. Count feasibility is checked against the minimum 26-byte record
    /// before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, count/size
    /// overflow, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        let wire_count = reader.read_u32_le()?;
        let count = usize::try_from(wire_count).map_err(|_| InventoryError::LengthOverflow {
            field: "equipment set count",
        })?;
        let minimum_bytes = count.checked_mul(MIN_EQUIPMENT_SET_BODY_LEN).ok_or(
            InventoryError::LengthOverflow {
                field: "minimum equipment set body",
            },
        )?;
        reader.require_remaining(minimum_bytes)?;

        let mut equipment_sets = Vec::new();
        equipment_sets
            .try_reserve_exact(count)
            .map_err(|source| ReadError::Allocation { source })?;
        for _ in 0..count {
            equipment_sets.push(EquipmentSetListItem::read(reader)?);
        }
        Self::try_new(equipment_sets)
    }

    /// Returns exact complete-body length.
    ///
    /// # Errors
    /// Returns typed count or checked-size overflow errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        let _ = u32::try_from(self.equipment_sets.len()).map_err(|_| {
            InventoryError::LengthOverflow {
                field: "equipment set count",
            }
        })?;
        let mut length = 4_usize;
        for equipment_set in &self.equipment_sets {
            length = checked_add(
                length,
                equipment_set.encoded_body_len()?,
                "equipment set list body",
            )?;
        }
        Ok(length)
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns typed count, checked-size, or output-allocation errors. No partial
    /// buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        let count = u32::try_from(self.equipment_sets.len()).map_err(|_| {
            InventoryError::LengthOverflow {
                field: "equipment set count",
            }
        })?;
        writer.write_u32_le(count)?;
        for equipment_set in &self.equipment_sets {
            equipment_set.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn validate_equipment_set_string(
    field: &'static str,
    actual_content_len: usize,
    maximum_content_len: usize,
) -> Result<(), InventoryError> {
    if actual_content_len > maximum_content_len {
        return Err(InventoryError::InvalidEquipmentSetString {
            field,
            maximum_content_len,
            actual_content_len,
        });
    }
    Ok(())
}

fn checked_add(left: usize, right: usize, field: &'static str) -> Result<usize, InventoryError> {
    left.checked_add(right)
        .ok_or(InventoryError::LengthOverflow { field })
}
