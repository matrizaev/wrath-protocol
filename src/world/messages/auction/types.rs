use super::AuctionError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Number of bytes in one Wrath auction-list entry.
pub const AUCTION_ENTRY_WIRE_SIZE: usize = 148;

/// One fixed-width enchantment record in an auction-list entry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuctionEnchantment {
    /// Raw enchantment identifier.
    pub id: u32,
    /// Raw duration word.
    pub duration: u32,
    /// Raw charge count.
    pub charges: u32,
}

impl AuctionEnchantment {
    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        Ok(Self {
            id: reader.read_u32_le()?,
            duration: reader.read_u32_le()?,
            charges: reader.read_u32_le()?,
        })
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), AuctionError> {
        writer.write_u32_le(self.id)?;
        writer.write_u32_le(self.duration)?;
        writer.write_u32_le(self.charges)?;
        Ok(())
    }
}

/// One complete 148-byte Wrath auction-list record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuctionEntry {
    /// Auction identifier.
    pub auction_id: u32,
    /// Item template identifier.
    pub item_id: u32,
    /// Seven enchantment records, in wire order.
    pub enchantments: [AuctionEnchantment; 7],
    /// Raw random-property identifier bits.
    pub item_random_property_id: u32,
    /// Raw item suffix factor.
    pub item_suffix_factor: u32,
    /// Raw item stack quantity.
    pub item_count: u32,
    /// Raw item charge word.
    pub item_charges: u32,
    /// Raw item flags; unknown bits are preserved.
    pub item_flags: u32,
    /// Full owner GUID.
    pub owner: Guid,
    /// Raw starting bid.
    pub start_bid: u32,
    /// Raw minimum next bid.
    pub minimum_bid: u32,
    /// Raw buyout amount.
    pub buyout_amount: u32,
    /// Remaining time in milliseconds, as an exact u32.
    pub time_left_ms: u32,
    /// Full current highest-bidder GUID.
    pub highest_bidder: Guid,
    /// Raw current highest bid.
    pub highest_bid: u32,
}

impl AuctionEntry {
    /// Exact body width of one entry, including all seven enchantments.
    pub const WIRE_SIZE: usize = AUCTION_ENTRY_WIRE_SIZE;

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        let auction_id = reader.read_u32_le()?;
        let item_id = reader.read_u32_le()?;
        let mut enchantments = [AuctionEnchantment {
            id: 0,
            duration: 0,
            charges: 0,
        }; 7];
        for enchantment in &mut enchantments {
            *enchantment = AuctionEnchantment::read(reader)?;
        }
        Ok(Self {
            auction_id,
            item_id,
            enchantments,
            item_random_property_id: reader.read_u32_le()?,
            item_suffix_factor: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
            item_charges: reader.read_u32_le()?,
            item_flags: reader.read_u32_le()?,
            owner: Guid::new(reader.read_u64_le()?),
            start_bid: reader.read_u32_le()?,
            minimum_bid: reader.read_u32_le()?,
            buyout_amount: reader.read_u32_le()?,
            time_left_ms: reader.read_u32_le()?,
            highest_bidder: Guid::new(reader.read_u64_le()?),
            highest_bid: reader.read_u32_le()?,
        })
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), AuctionError> {
        writer.write_u32_le(self.auction_id)?;
        writer.write_u32_le(self.item_id)?;
        for enchantment in self.enchantments {
            enchantment.write(writer)?;
        }
        writer.write_u32_le(self.item_random_property_id)?;
        writer.write_u32_le(self.item_suffix_factor)?;
        writer.write_u32_le(self.item_count)?;
        writer.write_u32_le(self.item_charges)?;
        writer.write_u32_le(self.item_flags)?;
        writer.write_u64_le(self.owner.value())?;
        writer.write_u32_le(self.start_bid)?;
        writer.write_u32_le(self.minimum_bid)?;
        writer.write_u32_le(self.buyout_amount)?;
        writer.write_u32_le(self.time_left_ms)?;
        writer.write_u64_le(self.highest_bidder.value())?;
        writer.write_u32_le(self.highest_bid)?;
        Ok(())
    }
}

/// One byte-pair criterion in an auction search request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuctionSort {
    /// Raw sort-column selector.
    pub column: u8,
    /// Raw descending selector byte; values other than zero/one are preserved.
    pub reversed: u8,
}

/// Raw Wrath auction search filters. Numeric selectors and flags stay lossless.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuctionSearchFilters {
    /// Minimum item level byte.
    pub minimum_level: u8,
    /// Maximum item level byte.
    pub maximum_level: u8,
    /// Raw inventory-slot selector.
    pub auction_slot_id: u32,
    /// Raw item-class selector.
    pub auction_main_category: u32,
    /// Raw item-subclass selector.
    pub auction_sub_category: u32,
    /// Raw item-quality selector, including unknown values.
    pub auction_quality: u32,
    /// Raw usable-filter byte.
    pub usable: u8,
    /// Raw get-all/full-list byte.
    pub is_full: u8,
}

pub(crate) fn copy_wire_bytes(bytes: &[u8]) -> Result<Vec<u8>, AuctionError> {
    let mut owned = Vec::new();
    owned
        .try_reserve_exact(bytes.len())
        .map_err(|source| crate::codec::ReadError::Allocation { source })?;
    owned.extend_from_slice(bytes);
    Ok(owned)
}

pub(crate) fn validate_c_string(bytes: &[u8], field: &'static str) -> Result<(), AuctionError> {
    if let Some(offset) = bytes.iter().position(|byte| *byte == 0) {
        return Err(AuctionError::EmbeddedNul { field, offset });
    }
    Ok(())
}
