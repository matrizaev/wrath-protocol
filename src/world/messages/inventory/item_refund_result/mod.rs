//! Wire message `SMSG_ITEM_REFUND_RESULT` (S→C, opcode `0x04B5`).

use std::num::NonZeroU32;

use super::InventoryError;
use super::item_refund_info_response::ItemRefundExtra;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Success-only costs and required item records in refund result.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemRefundSuccess {
    /// Raw money-cost word.
    pub money_cost: u32,
    /// Raw honor-point cost.
    pub honor_point_cost: u32,
    /// Raw arena-point cost.
    pub arena_point_cost: u32,
    /// Exactly five raw item-ID/amount pairs.
    pub extra_items: [ItemRefundExtra; 5],
}

/// Refund result selector and conditional tail.
///
/// Native client reads selector as u32. Zero carries success details; any
/// nonzero u32 is preserved as a failure code and carries no further fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ItemRefundResult {
    /// Successful refund with its fixed cost tail.
    Success(ItemRefundSuccess),
    /// Nonzero raw failure code, including values unknown to pinned enums.
    Failure(NonZeroU32),
}

/// Refund outcome for one item (`SMSG_ITEM_REFUND_RESULT`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemRefundResult {
    /// Full item GUID.
    pub item_guid: Guid,
    /// Raw-width result and conditional success data.
    pub result: ItemRefundResult,
}

impl SmsgItemRefundResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04B5;

    /// Decodes one complete failure (12-byte) or success (64-byte) body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, InventoryError> {
        let item_guid = Guid::new(reader.read_u64_le()?);
        let raw_result = reader.read_u32_le()?;
        let result = match NonZeroU32::new(raw_result) {
            Some(code) => ItemRefundResult::Failure(code),
            None => ItemRefundResult::Success(Self::read_success(reader)?),
        };
        Ok(Self { item_guid, result })
    }

    /// Returns exact body length for selected result branch.
    ///
    /// # Errors
    /// The fixed conditional body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        match self.result {
            ItemRefundResult::Success(_) => Ok(64),
            ItemRefundResult::Failure(_) => Ok(12),
        }
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.item_guid.value())?;
        match self.result {
            ItemRefundResult::Success(details) => {
                writer.write_u32_le(0)?;
                writer.write_u32_le(details.money_cost)?;
                writer.write_u32_le(details.honor_point_cost)?;
                writer.write_u32_le(details.arena_point_cost)?;
                for extra in details.extra_items {
                    writer.write_u32_le(extra.item_id)?;
                    writer.write_u32_le(extra.amount)?;
                }
            }
            ItemRefundResult::Failure(code) => writer.write_u32_le(code.get())?,
        }
        Ok(writer.finish())
    }

    fn read_success(reader: &mut Reader<'_>) -> Result<ItemRefundSuccess, InventoryError> {
        let money_cost = reader.read_u32_le()?;
        let honor_point_cost = reader.read_u32_le()?;
        let arena_point_cost = reader.read_u32_le()?;
        let extra_items = [
            Self::read_extra(reader)?,
            Self::read_extra(reader)?,
            Self::read_extra(reader)?,
            Self::read_extra(reader)?,
            Self::read_extra(reader)?,
        ];
        Ok(ItemRefundSuccess {
            money_cost,
            honor_point_cost,
            arena_point_cost,
            extra_items,
        })
    }

    fn read_extra(reader: &mut Reader<'_>) -> Result<ItemRefundExtra, InventoryError> {
        Ok(ItemRefundExtra {
            item_id: reader.read_u32_le()?,
            amount: reader.read_u32_le()?,
        })
    }
}
