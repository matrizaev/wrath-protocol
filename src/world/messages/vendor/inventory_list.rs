//! Wire message: `SMSG_LIST_INVENTORY` (S→C, opcode `0x019F`).

use std::collections::TryReserveError;

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One fixed-width vendor-list record: eight little-endian u32 words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct VendorItem {
    /// Raw displayed slot number.
    pub slot: u32,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw display identifier.
    pub display_id: u32,
    /// Raw availability word; `u32::MAX` sentinel remains unchanged.
    pub availability: u32,
    /// Raw price word.
    pub price: u32,
    /// Raw maximum durability.
    pub max_durability: u32,
    /// Raw stack/buy count.
    pub buy_count: u32,
    /// Raw extended-cost identifier.
    pub extended_cost: u32,
}

impl VendorItem {
    const ENCODED_BODY_LEN: usize = 32;

    fn decode(reader: &mut Reader<'_>) -> Result<Self, VendorError> {
        Ok(Self {
            slot: reader.read_u32_le()?,
            item_id: reader.read_u32_le()?,
            display_id: reader.read_u32_le()?,
            availability: reader.read_u32_le()?,
            price: reader.read_u32_le()?,
            max_durability: reader.read_u32_le()?,
            buy_count: reader.read_u32_le()?,
            extended_cost: reader.read_u32_le()?,
        })
    }

    fn encode(&self, writer: &mut Writer) -> Result<(), VendorError> {
        writer.write_u32_le(self.slot)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.display_id)?;
        writer.write_u32_le(self.availability)?;
        writer.write_u32_le(self.price)?;
        writer.write_u32_le(self.max_durability)?;
        writer.write_u32_le(self.buy_count)?;
        writer.write_u32_le(self.extended_cost)?;
        Ok(())
    }
}

/// Vendor inventory result (`SMSG_LIST_INVENTORY`, S→C, opcode `0x019F`).
///
/// Count is a u8. Nonzero count carries that many 32-byte records. Zero count
/// carries one raw result octet; this field relationship is validated at
/// construction and decode.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgListInventory {
    vendor_guid: Guid,
    items: Vec<VendorItem>,
    empty_result: Option<u8>,
}

impl SmsgListInventory {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x019F;

    /// Constructs a list with the native count-selected result shape.
    ///
    /// `empty_result` must be present exactly when `items` is empty.
    ///
    /// # Errors
    /// Returns a count-overflow or count/result-shape error.
    pub fn new(
        vendor_guid: Guid,
        items: Vec<VendorItem>,
        empty_result: Option<u8>,
    ) -> Result<Self, VendorError> {
        let value = Self {
            vendor_guid,
            items,
            empty_result,
        };
        value.checked_count_and_len()?;
        Ok(value)
    }

    /// Returns full vendor GUID.
    pub const fn vendor_guid(&self) -> Guid {
        self.vendor_guid
    }

    /// Returns item records in wire order.
    #[must_use]
    pub fn items(&self) -> &[VendorItem] {
        &self.items
    }

    /// Returns zero-count result octet, or `None` for a nonempty list.
    #[must_use]
    pub const fn empty_result(&self) -> Option<u8> {
        self.empty_result
    }

    /// Decodes one complete count-selected body.
    ///
    /// The zero-count shape is 10 bytes. Nonzero-count shape is
    /// `9 + 32 * count` bytes, with count encoded as u8. The entire record
    /// region and trailing-byte boundary are checked before list allocation.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, arithmetic, or allocation
    /// errors. A malformed body is rejected before a validated value exists.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let vendor_guid = Guid::read_full(&mut reader)?;
        let count = reader.read_u8()?;

        if count == 0 {
            let empty_result = reader.read_u8()?;
            reader.finish()?;
            return Self::new(vendor_guid, Vec::new(), Some(empty_result));
        }

        let item_count = usize::from(count);
        let records_len = item_count.checked_mul(VendorItem::ENCODED_BODY_LEN).ok_or(
            VendorError::LengthOverflow {
                field: "vendor item records",
            },
        )?;
        let record_bytes = reader.take(records_len)?;
        reader.finish()?;

        let mut records = Reader::new(record_bytes);
        let mut items = Vec::new();
        items
            .try_reserve_exact(item_count)
            .map_err(|source: TryReserveError| VendorError::Allocation { source })?;
        for _ in 0..item_count {
            items.push(VendorItem::decode(&mut records)?);
        }
        records.finish()?;
        Self::new(vendor_guid, items, None)
    }

    /// Returns exact count-selected body length.
    ///
    /// # Errors
    /// Returns count/result-shape or checked-arithmetic errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, VendorError> {
        self.checked_count_and_len().map(|(_, length)| length)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns count/result-shape, checked-size, or output-allocation errors;
    /// no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let (count, body_len) = self.checked_count_and_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u8(count)?;
        if let Some(result) = self.empty_result {
            writer.write_u8(result)?;
        }
        for item in &self.items {
            item.encode(&mut writer)?;
        }
        Ok(writer.finish())
    }

    fn checked_count_and_len(&self) -> Result<(u8, usize), VendorError> {
        let count = u8::try_from(self.items.len()).map_err(|_| VendorError::CountTooLarge {
            count: self.items.len(),
            maximum: u8::MAX,
        })?;
        let has_empty_result = self.empty_result.is_some();
        if self.items.is_empty() != has_empty_result {
            return Err(VendorError::EmptyResultPresence {
                item_count: self.items.len(),
                present: has_empty_result,
            });
        }

        let payload_len = if self.items.is_empty() {
            1
        } else {
            self.items
                .len()
                .checked_mul(VendorItem::ENCODED_BODY_LEN)
                .ok_or(VendorError::LengthOverflow {
                    field: "vendor item records",
                })?
        };
        let body_len = 9usize
            .checked_add(payload_len)
            .ok_or(VendorError::LengthOverflow {
                field: "vendor list body",
            })?;
        Ok((count, body_len))
    }
}
