//! Wire message `CMSG_EQUIPMENT_SET_USE` (C→S, opcode `0x04D5`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

const EQUIPMENT_SLOT_COUNT: usize = 19;
const MIN_ENTRY_LEN: usize = 3;
const MAX_ENTRY_LEN: usize = 11;

/// One equipment slot in `CMSG_EQUIPMENT_SET_USE`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct EquipmentSetUseEntry {
    /// Packed item GUID, retaining zero/one sentinel values.
    pub item_guid: Guid,
    /// Raw source-bag octet.
    pub source_bag: u8,
    /// Raw source-slot octet.
    pub source_slot: u8,
}

impl EquipmentSetUseEntry {
    /// Constructs one lossless equipment-slot record.
    pub const fn new(item_guid: Guid, source_bag: u8, source_slot: u8) -> Self {
        Self {
            item_guid,
            source_bag,
            source_slot,
        }
    }

    fn encoded_len(self) -> Result<usize, InventoryError> {
        let length = self.item_guid.encoded_packed_len();
        checked_add(length, 2, "equipment-set source fields")
    }

    fn write(self, writer: &mut Writer) -> Result<(), InventoryError> {
        self.item_guid.write_packed(writer)?;
        writer.write_u8(self.source_bag)?;
        writer.write_u8(self.source_slot)?;
        Ok(())
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        let item_guid = Guid::read_packed(reader)?;
        let source_bag = reader.read_u8()?;
        let source_slot = reader.read_u8()?;
        Ok(Self::new(item_guid, source_bag, source_slot))
    }
}

/// Complete client-to-server equipment-set use request with exactly 19 slots.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgEquipmentSetUse {
    entries: [EquipmentSetUseEntry; EQUIPMENT_SLOT_COUNT],
}

impl CmsgEquipmentSetUse {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x04D5;

    /// Minimum body length when all packed GUIDs are zero: 57 bytes.
    pub const MIN_BODY_LEN: usize = EQUIPMENT_SLOT_COUNT * MIN_ENTRY_LEN;
    /// Maximum body length when all packed GUIDs use eight payload bytes: 209 bytes.
    pub const MAX_BODY_LEN: usize = EQUIPMENT_SLOT_COUNT * MAX_ENTRY_LEN;

    /// Constructs a request with exactly 19 records.
    pub const fn new(entries: [EquipmentSetUseEntry; EQUIPMENT_SLOT_COUNT]) -> Self {
        Self { entries }
    }

    /// Borrows all 19 entries in native wire order.
    #[must_use]
    pub const fn entries(&self) -> &[EquipmentSetUseEntry; EQUIPMENT_SLOT_COUNT] {
        &self.entries
    }

    /// Decodes one complete body.
    ///
    /// Each of exactly 19 records is a packed GUID followed by raw source-bag
    /// and source-slot octets. No count field is present. Minimum feasible input
    /// is checked before reading records.
    ///
    /// # Errors
    /// Returns typed truncation, checked-size, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        reader.require_remaining(Self::MIN_BODY_LEN)?;
        let entries = [
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
            EquipmentSetUseEntry::read(&mut reader)?,
        ];
        reader.finish()?;
        Ok(Self::new(entries))
    }

    /// Returns exact complete-body length.
    ///
    /// # Errors
    /// Returns a typed checked-size error.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        let mut length = 0_usize;
        for entry in self.entries {
            length = checked_add(length, entry.encoded_len()?, "equipment-set-use body")?;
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
        for entry in self.entries {
            entry.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn checked_add(left: usize, right: usize, field: &'static str) -> Result<usize, InventoryError> {
    left.checked_add(right)
        .ok_or(InventoryError::LengthOverflow { field })
}
