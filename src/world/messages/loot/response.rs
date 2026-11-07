//! Wire message: `SMSG_LOOT_RESPONSE` (S→C, opcode `0x0160`).

use std::collections::TryReserveError;

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One loot entry: 22 bytes, with five raw u32 values and two raw octets.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LootItem {
    /// Raw loot-slot octet.
    pub slot: u8,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw item quantity.
    pub count: u32,
    /// Raw display identifier.
    pub display_id: u32,
    /// Raw random suffix word.
    pub random_suffix: u32,
    /// Raw random-property word, preserving its full u32 bit pattern.
    pub random_property: u32,
    /// Raw loot-slot type octet.
    pub slot_type: u8,
}

impl LootItem {
    const ENCODED_BODY_LEN: usize = 22;

    fn decode(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        Ok(Self {
            slot: reader.read_u8()?,
            item_id: reader.read_u32_le()?,
            count: reader.read_u32_le()?,
            display_id: reader.read_u32_le()?,
            random_suffix: reader.read_u32_le()?,
            random_property: reader.read_u32_le()?,
            slot_type: reader.read_u8()?,
        })
    }

    fn encode(&self, writer: &mut Writer) -> Result<(), LootError> {
        writer.write_u8(self.slot)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.count)?;
        writer.write_u32_le(self.display_id)?;
        writer.write_u32_le(self.random_suffix)?;
        writer.write_u32_le(self.random_property)?;
        writer.write_u8(self.slot_type)?;
        Ok(())
    }
}

/// Native-selected loot response body.
///
/// Method zero selects only `Error`; any nonzero raw method selects `Items`,
/// including an empty success list. Unknown method, error, item-type and
/// random-property values remain lossless.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum LootResponseBody {
    /// Error response tail: one raw error octet and no success fields.
    Error {
        /// Raw loot error value.
        error: u8,
    },
    /// Successful/non-error response tail: u32 money, u8 count, then records.
    Items {
        /// Raw money word.
        gold: u32,
        /// Counted loot entries in wire order.
        items: Vec<LootItem>,
    },
}

/// Loot response (`SMSG_LOOT_RESPONSE`, S→C, opcode `0x0160`).
///
/// The raw method byte is the sole layout selector: zero means a 10-byte
/// error body; nonzero means `14 + 22 * count` bytes. Native UI display clamps
/// do not constrain the u8 wire count.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootResponse {
    guid: Guid,
    loot_method: u8,
    body: LootResponseBody,
}

impl SmsgLootResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0160;

    /// Constructs a response whose method selector matches its body variant.
    ///
    /// Method zero requires `Error`; nonzero methods require `Items`.
    ///
    /// # Errors
    /// Returns selector/body mismatch or u8 item-count overflow.
    pub fn try_new(guid: Guid, loot_method: u8, body: LootResponseBody) -> Result<Self, LootError> {
        let value = Self {
            guid,
            loot_method,
            body,
        };
        value.checked_count_and_len()?;
        Ok(value)
    }

    /// Returns full source GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw loot-method selector.
    #[must_use]
    pub const fn loot_method(&self) -> u8 {
        self.loot_method
    }

    /// Returns the selector-validated response body.
    #[must_use]
    pub const fn body(&self) -> &LootResponseBody {
        &self.body
    }

    /// Decodes one complete native-selected body.
    ///
    /// Error shape: `guid:u64 + method:u8(0) + error:u8` (10 bytes). Non-error
    /// shape: `guid:u64 + method:u8 + gold:u32 + count:u8 + count*22-byte item`
    /// records. The counted region and complete-message boundary are validated
    /// before reserving item storage.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, arithmetic, or
    /// allocation errors. Unknown nonzero method and item field values survive.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        let guid = Guid::read_full(reader)?;
        let loot_method = reader.read_u8()?;

        let body = if loot_method == 0 {
            let error = reader.read_u8()?;
            LootResponseBody::Error { error }
        } else {
            let gold = reader.read_u32_le()?;
            let count = reader.read_u8()?;
            let item_count = usize::from(count);
            let records_len = item_count.checked_mul(LootItem::ENCODED_BODY_LEN).ok_or(
                LootError::LengthOverflow {
                    field: "loot item records",
                },
            )?;
            let record_bytes = reader.take(records_len)?;

            let mut records = Reader::new(record_bytes);
            let mut items = Vec::new();
            items
                .try_reserve_exact(item_count)
                .map_err(|source: TryReserveError| LootError::Allocation { source })?;
            for _ in 0..item_count {
                items.push(LootItem::decode(&mut records)?);
            }
            records.finish()?;
            LootResponseBody::Items { gold, items }
        };

        Self::try_new(guid, loot_method, body)
    }

    /// Returns exact body length selected by raw loot method.
    ///
    /// # Errors
    /// Returns selector/body mismatch, u8 count overflow, or checked-size errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, LootError> {
        self.checked_count_and_len().map(|(_, length)| length)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns selector/body mismatch, u8 count overflow, checked-size, or
    /// output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let (count, body_len) = self.checked_count_and_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.loot_method)?;
        match &self.body {
            LootResponseBody::Error { error } => writer.write_u8(*error)?,
            LootResponseBody::Items { gold, items } => {
                writer.write_u32_le(*gold)?;
                writer.write_u8(count)?;
                for item in items {
                    item.encode(&mut writer)?;
                }
            }
        }
        Ok(writer.finish())
    }

    fn checked_count_and_len(&self) -> Result<(u8, usize), LootError> {
        let is_error_method = self.loot_method == 0;
        let has_error_body = matches!(self.body, LootResponseBody::Error { .. });
        if is_error_method != has_error_body {
            return Err(LootError::ResponseShape {
                loot_method: self.loot_method,
                has_error_body,
            });
        }

        match &self.body {
            LootResponseBody::Error { .. } => Ok((0, 10)),
            LootResponseBody::Items { items, .. } => {
                let count = u8::try_from(items.len()).map_err(|_| LootError::CountTooLarge {
                    count: items.len(),
                    maximum: u8::MAX,
                })?;
                let records_len = items.len().checked_mul(LootItem::ENCODED_BODY_LEN).ok_or(
                    LootError::LengthOverflow {
                        field: "loot item records",
                    },
                )?;
                let body_len =
                    14usize
                        .checked_add(records_len)
                        .ok_or(LootError::LengthOverflow {
                            field: "loot response body",
                        })?;
                Ok((count, body_len))
            }
        }
    }
}
