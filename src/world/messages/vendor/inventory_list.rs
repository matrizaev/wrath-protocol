//! Wire message: `SMSG_LIST_INVENTORY` (S→C, opcode `0x019F`).

use std::collections::TryReserveError;

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

const MAX_VENDOR_ITEM_COUNT: u8 = 150;

/// Construction fields for one fixed-width vendor-list record.
///
/// Values are raw little-endian `u32` words in wire order.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct VendorItemFields {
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

/// One fixed-width vendor-list record: eight little-endian u32 words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct VendorItem {
    slot: u32,
    item_id: u32,
    display_id: u32,
    availability: u32,
    price: u32,
    max_durability: u32,
    buy_count: u32,
    extended_cost: u32,
}

impl From<VendorItemFields> for VendorItem {
    fn from(fields: VendorItemFields) -> Self {
        Self {
            slot: fields.slot,
            item_id: fields.item_id,
            display_id: fields.display_id,
            availability: fields.availability,
            price: fields.price,
            max_durability: fields.max_durability,
            buy_count: fields.buy_count,
            extended_cost: fields.extended_cost,
        }
    }
}

impl VendorItem {
    const ENCODED_BODY_LEN: usize = 32;

    /// Returns raw displayed slot number.
    #[must_use]
    pub const fn slot(&self) -> u32 {
        self.slot
    }

    /// Returns raw item identifier.
    #[must_use]
    pub const fn item_id(&self) -> u32 {
        self.item_id
    }

    /// Returns raw display identifier.
    #[must_use]
    pub const fn display_id(&self) -> u32 {
        self.display_id
    }

    /// Returns raw availability word.
    #[must_use]
    pub const fn availability(&self) -> u32 {
        self.availability
    }

    /// Returns raw price word.
    #[must_use]
    pub const fn price(&self) -> u32 {
        self.price
    }

    /// Returns raw maximum durability.
    #[must_use]
    pub const fn max_durability(&self) -> u32 {
        self.max_durability
    }

    /// Returns raw stack/buy count.
    #[must_use]
    pub const fn buy_count(&self) -> u32 {
        self.buy_count
    }

    /// Returns raw extended-cost identifier.
    #[must_use]
    pub const fn extended_cost(&self) -> u32 {
        self.extended_cost
    }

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

/// Count-selected contents of `SMSG_LIST_INVENTORY` (S→C, opcode `0x019F`).
///
/// The empty branch carries one raw result octet. The items branch carries
/// 1–150 fixed-width 32-byte records when passed to [`SmsgListInventory::try_new`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum VendorInventoryContents {
    /// Zero records followed by one raw result octet.
    Empty {
        /// Raw result octet following the zero count.
        result: u8,
    },
    /// One or more 32-byte records, capped at native maximum 150.
    Items(Vec<VendorItem>),
}

/// Vendor inventory result (`SMSG_LIST_INVENTORY`, S→C, opcode `0x019F`).
///
/// The wire count is a u8 with native maximum 150. Its conditional body shape
/// is represented by [`VendorInventoryContents`], not independent count/result
/// fields.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgListInventory {
    vendor_guid: Guid,
    contents: VendorInventoryContents,
}

impl SmsgListInventory {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x019F;

    /// Constructs a list with one explicit native count-selected layout.
    ///
    /// # Errors
    /// Returns an empty-items-branch or over-limit-count error.
    pub fn try_new(
        vendor_guid: Guid,
        contents: VendorInventoryContents,
    ) -> Result<Self, VendorError> {
        let value = Self {
            vendor_guid,
            contents,
        };
        value.checked_count_and_len()?;
        Ok(value)
    }

    /// Returns full vendor GUID.
    pub const fn vendor_guid(&self) -> Guid {
        self.vendor_guid
    }

    /// Returns count-selected contents in wire order.
    #[must_use]
    pub const fn contents(&self) -> &VendorInventoryContents {
        &self.contents
    }

    /// Decodes one complete count-selected body.
    ///
    /// The zero-count shape is 10 bytes. Nonzero-count shape is
    /// `9 + 32 * count` bytes for counts 1 through 150. Counts above 150 are
    /// rejected before record reads. The entire record region and trailing-byte
    /// boundary are checked before list allocation.
    ///
    /// # Errors
    /// Returns typed over-limit-count, truncation, trailing-byte, arithmetic,
    /// or allocation errors. A malformed body is rejected before a validated
    /// value exists.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, VendorError> {
        let vendor_guid = Guid::read_full(reader)?;
        let count = reader.read_u8()?;
        if count > MAX_VENDOR_ITEM_COUNT {
            return Err(VendorError::CountTooLarge {
                count: usize::from(count),
                maximum: MAX_VENDOR_ITEM_COUNT,
            });
        }

        if count == 0 {
            let empty_result = reader.read_u8()?;
            return Self::try_new(
                vendor_guid,
                VendorInventoryContents::Empty {
                    result: empty_result,
                },
            );
        }

        let item_count = usize::from(count);
        let records_len = item_count.checked_mul(VendorItem::ENCODED_BODY_LEN).ok_or(
            VendorError::LengthOverflow {
                field: "vendor item records",
            },
        )?;
        let record_bytes = reader.take(records_len)?;

        let mut records = Reader::new(record_bytes);
        let mut items = Vec::new();
        items
            .try_reserve_exact(item_count)
            .map_err(|source: TryReserveError| VendorError::Allocation { source })?;
        for _ in 0..item_count {
            items.push(VendorItem::decode(&mut records)?);
        }
        records.finish()?;
        Self::try_new(vendor_guid, VendorInventoryContents::Items(items))
    }

    /// Returns exact count-selected body length.
    ///
    /// # Errors
    /// Returns empty-items-branch, over-limit-count, or checked-arithmetic
    /// errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, VendorError> {
        self.checked_count_and_len().map(|(_, length)| length)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns empty-items-branch, over-limit-count, checked-size, or output-
    /// allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let (count, body_len) = self.checked_count_and_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.vendor_guid.value())?;
        writer.write_u8(count)?;
        match &self.contents {
            VendorInventoryContents::Empty { result } => writer.write_u8(*result)?,
            VendorInventoryContents::Items(items) => {
                for item in items {
                    item.encode(&mut writer)?;
                }
            }
        }
        Ok(writer.finish())
    }

    fn checked_count_and_len(&self) -> Result<(u8, usize), VendorError> {
        let (count, payload_len) = match &self.contents {
            VendorInventoryContents::Empty { .. } => (0, 1),
            VendorInventoryContents::Items(items) => {
                if items.is_empty() {
                    return Err(VendorError::EmptyItemRecords);
                }
                let count = u8::try_from(items.len()).map_err(|_| VendorError::CountTooLarge {
                    count: items.len(),
                    maximum: MAX_VENDOR_ITEM_COUNT,
                })?;
                if count > MAX_VENDOR_ITEM_COUNT {
                    return Err(VendorError::CountTooLarge {
                        count: items.len(),
                        maximum: MAX_VENDOR_ITEM_COUNT,
                    });
                }
                let payload_len = items
                    .len()
                    .checked_mul(VendorItem::ENCODED_BODY_LEN)
                    .ok_or(VendorError::LengthOverflow {
                        field: "vendor item records",
                    })?;
                (count, payload_len)
            }
        };
        let body_len = 9usize
            .checked_add(payload_len)
            .ok_or(VendorError::LengthOverflow {
                field: "vendor list body",
            })?;
        Ok((count, body_len))
    }
}
