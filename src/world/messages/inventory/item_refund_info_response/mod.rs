//! Wire message `SMSG_ITEM_REFUND_INFO_RESPONSE` (S→C, opcode `0x04B2`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One item-ID/amount pair in refund extended-cost data.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemRefundExtra {
    /// Raw item ID.
    pub item_id: u32,
    /// Raw required amount.
    pub amount: u32,
}

/// Initial refundable-item details (`SMSG_ITEM_REFUND_INFO_RESPONSE`, S→C).
///
/// Body contains a full item GUID, three u32 cost values, exactly five
/// item-ID/amount pairs, then two raw u32 words. The final two words are
/// retained without application interpretation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemRefundInfoResponse {
    /// Full item GUID.
    pub item_guid: Guid,
    /// Raw money-cost word.
    pub money_cost: u32,
    /// Raw honor-point cost.
    pub honor_point_cost: u32,
    /// Raw arena-point cost.
    pub arena_point_cost: u32,
    /// Exactly five raw item-ID/amount pairs.
    pub extra_items: [ItemRefundExtra; 5],
    /// Raw trailing word whose meaning is unspecified by this codec.
    pub unknown1: u32,
    /// Raw elapsed-time word; unit is not interpreted.
    pub time_since_loss: u32,
}

impl SmsgItemRefundInfoResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04B2;

    /// Decodes one complete 68-byte body.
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
        Ok(Self {
            item_guid: Guid::new(reader.read_u64_le()?),
            money_cost: reader.read_u32_le()?,
            honor_point_cost: reader.read_u32_le()?,
            arena_point_cost: reader.read_u32_le()?,
            extra_items: [
                Self::read_extra(reader)?,
                Self::read_extra(reader)?,
                Self::read_extra(reader)?,
                Self::read_extra(reader)?,
                Self::read_extra(reader)?,
            ],
            unknown1: reader.read_u32_le()?,
            time_since_loss: reader.read_u32_le()?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(68)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(68)?;
        writer.write_u64_le(self.item_guid.value())?;
        writer.write_u32_le(self.money_cost)?;
        writer.write_u32_le(self.honor_point_cost)?;
        writer.write_u32_le(self.arena_point_cost)?;
        for extra in self.extra_items {
            writer.write_u32_le(extra.item_id)?;
            writer.write_u32_le(extra.amount)?;
        }
        writer.write_u32_le(self.unknown1)?;
        writer.write_u32_le(self.time_since_loss)?;
        Ok(writer.finish())
    }

    fn read_extra(reader: &mut Reader<'_>) -> Result<ItemRefundExtra, InventoryError> {
        Ok(ItemRefundExtra {
            item_id: reader.read_u32_le()?,
            amount: reader.read_u32_le()?,
        })
    }
}
