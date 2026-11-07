//! Wire message `SMSG_INVENTORY_CHANGE_FAILURE` (S→C, opcode `0x0112`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Result-selected tail on an inventory-change failure.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum InventoryFailureExtra {
    /// No result-specific tail.
    None,
    /// Required level u32, selected by result 1 or 87.
    RequiredLevel(u32),
    /// Full GUID, raw u32 slot, full GUID; selected by result 81.
    AutoEquipBindConfirm {
        /// First full GUID.
        first_item: Guid,
        /// Raw slot word.
        slot: u32,
        /// Second full GUID.
        second_item: Guid,
    },
    /// Raw u32 category, selected by result 84, 85, or 89.
    LimitCategory(u32),
}

/// Nonzero-result base fields and result-specific tail.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InventoryFailureDetails {
    /// First full item GUID.
    pub item1: Guid,
    /// Second full item GUID.
    pub item2: Guid,
    /// Raw bag-subclass octet.
    pub bag_type_subclass: u8,
    /// Result-selected tail.
    pub extra: InventoryFailureExtra,
}

/// Candidate fields for `SMSG_INVENTORY_CHANGE_FAILURE`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InventoryChangeFailureFields {
    /// Raw inventory-result octet.
    pub result: u8,
    /// Absent for success result zero; present for every nonzero result.
    pub details: Option<InventoryFailureDetails>,
}

/// Inventory operation failure (`SMSG_INVENTORY_CHANGE_FAILURE`, S→C,
/// opcode `0x0112`). Result zero is one byte. Nonzero results add two full
/// GUIDs and a raw bag-subclass byte, with native result-selected tails.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInventoryChangeFailure(InventoryChangeFailureFields);

impl TryFrom<InventoryChangeFailureFields> for SmsgInventoryChangeFailure {
    type Error = InventoryError;

    fn try_from(fields: InventoryChangeFailureFields) -> Result<Self, Self::Error> {
        let details_selected = fields.result != 0;
        if details_selected != fields.details.is_some() {
            return Err(InventoryError::ConditionalFieldMismatch {
                field: "nonzero-result base fields",
                selector: fields.result,
                expected: details_selected,
                present: fields.details.is_some(),
            });
        }
        if let Some(details) = fields.details {
            let (field, branch_matches) = match fields.result {
                1 | 87 => (
                    "required-level word",
                    matches!(details.extra, InventoryFailureExtra::RequiredLevel(_)),
                ),
                81 => (
                    "auto-equip bind-confirm fields",
                    matches!(
                        details.extra,
                        InventoryFailureExtra::AutoEquipBindConfirm { .. }
                    ),
                ),
                84 | 85 | 89 => (
                    "limit-category word",
                    matches!(details.extra, InventoryFailureExtra::LimitCategory(_)),
                ),
                _ => (
                    "no result-specific tail",
                    matches!(details.extra, InventoryFailureExtra::None),
                ),
            };
            if !branch_matches {
                return Err(InventoryError::ConditionalFieldMismatch {
                    field,
                    selector: fields.result,
                    expected: true,
                    present: false,
                });
            }
        }
        Ok(Self(fields))
    }
}

impl SmsgInventoryChangeFailure {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0112;

    /// Constructs a message after validating result-selected fields.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when result and field branches differ.
    pub fn try_new(fields: InventoryChangeFailureFields) -> Result<Self, InventoryError> {
        Self::try_from(fields)
    }

    /// Borrows validated message fields.
    #[must_use]
    pub const fn fields(&self) -> &InventoryChangeFailureFields {
        &self.0
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation, primitive, selector, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        let result = reader.read_u8()?;
        let details = if result == 0 {
            None
        } else {
            let item1 = Guid::read_full(reader)?;
            let item2 = Guid::read_full(reader)?;
            let bag_type_subclass = reader.read_u8()?;
            let extra = match result {
                1 | 87 => InventoryFailureExtra::RequiredLevel(reader.read_u32_le()?),
                81 => InventoryFailureExtra::AutoEquipBindConfirm {
                    first_item: Guid::read_full(reader)?,
                    slot: reader.read_u32_le()?,
                    second_item: Guid::read_full(reader)?,
                },
                84 | 85 | 89 => InventoryFailureExtra::LimitCategory(reader.read_u32_le()?),
                _ => InventoryFailureExtra::None,
            };
            Some(InventoryFailureDetails {
                item1,
                item2,
                bag_type_subclass,
                extra,
            })
        };
        Self::try_new(InventoryChangeFailureFields { result, details })
    }

    /// Returns exact selector-derived body length.
    ///
    /// # Errors
    /// This bounded body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        let Some(details) = self.0.details else {
            return Ok(1);
        };
        match details.extra {
            InventoryFailureExtra::None => Ok(18),
            InventoryFailureExtra::RequiredLevel(_) | InventoryFailureExtra::LimitCategory(_) => {
                Ok(22)
            }
            InventoryFailureExtra::AutoEquipBindConfirm { .. } => Ok(38),
        }
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.0.result)?;
        if let Some(details) = self.0.details {
            writer.write_u64_le(details.item1.value())?;
            writer.write_u64_le(details.item2.value())?;
            writer.write_u8(details.bag_type_subclass)?;
            match details.extra {
                InventoryFailureExtra::None => {}
                InventoryFailureExtra::RequiredLevel(level) => writer.write_u32_le(level)?,
                InventoryFailureExtra::AutoEquipBindConfirm {
                    first_item,
                    slot,
                    second_item,
                } => {
                    writer.write_u64_le(first_item.value())?;
                    writer.write_u32_le(slot)?;
                    writer.write_u64_le(second_item.value())?;
                }
                InventoryFailureExtra::LimitCategory(category) => {
                    writer.write_u32_le(category)?;
                }
            }
        }
        Ok(writer.finish())
    }
}
