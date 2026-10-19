//! Wire message: `CMSG_AUCTION_SELL_ITEM` (C→S, opcode `0x0256`).

use std::collections::TryReserveError;

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

const ITEM_WIRE_LEN: usize = 12;
const FIXED_WIRE_LEN: usize = 24;
const TRAILING_WORDS_LEN: usize = 12;

/// One auction item record: full item GUID followed by raw item count.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuctionItem {
    guid: Guid,
    count: u32,
}

impl AuctionItem {
    /// Creates auction item record.
    pub const fn new(guid: Guid, count: u32) -> Self {
        Self { guid, count }
    }

    /// Returns item's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw item count.
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.count
    }
}

/// Auction listing (`CMSG_AUCTION_SELL_ITEM`, C→S, opcode `0x0256`).
///
/// Body contains auctioneer GUID, u32 item-record count, that many
/// `(item GUID, u32 count)` records, then starting bid, buyout, and duration
/// in minutes as u32 words. The single-auction UI path emits one item record;
/// client bulk-sell path and pinned server reader establish counted records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionSellItem {
    auctioneer: Guid,
    items: Vec<AuctionItem>,
    starting_bid: u32,
    buyout: u32,
    auction_duration_in_minutes: u32,
}

impl CmsgAuctionSellItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0256;

    /// Creates listing while validating native count width and checked size.
    ///
    /// # Errors
    /// Returns count conversion or size overflow errors.
    pub fn try_new(
        auctioneer: Guid,
        items: Vec<AuctionItem>,
        starting_bid: u32,
        buyout: u32,
        auction_duration_in_minutes: u32,
    ) -> Result<Self, VendorError> {
        let value = Self {
            auctioneer,
            items,
            starting_bid,
            buyout,
            auction_duration_in_minutes,
        };
        value.checked_item_count()?;
        value.encoded_body_len()?;
        Ok(value)
    }

    /// Returns auctioneer's full GUID.
    pub const fn auctioneer(&self) -> Guid {
        self.auctioneer
    }

    /// Returns ordered auction item records.
    #[must_use]
    pub fn items(&self) -> &[AuctionItem] {
        &self.items
    }

    /// Returns raw starting bid.
    #[must_use]
    pub const fn starting_bid(&self) -> u32 {
        self.starting_bid
    }

    /// Returns raw buyout amount.
    #[must_use]
    pub const fn buyout(&self) -> u32 {
        self.buyout
    }

    /// Returns raw duration in minutes.
    #[must_use]
    pub const fn auction_duration_in_minutes(&self) -> u32 {
        self.auction_duration_in_minutes
    }

    /// Decodes one complete count-delimited listing body.
    ///
    /// Count feasibility includes the fixed 12-byte suffix before allocation
    /// or iteration. Count zero is retained as a structural wire representation.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, allocation, or size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let auctioneer = Guid::new(reader.read_u64_le()?);
        let count =
            usize::try_from(reader.read_u32_le()?).map_err(|_| VendorError::LengthOverflow {
                field: "auction item count conversion",
            })?;
        let item_bytes = count
            .checked_mul(ITEM_WIRE_LEN)
            .ok_or(VendorError::LengthOverflow {
                field: "auction item records",
            })?;
        let required =
            item_bytes
                .checked_add(TRAILING_WORDS_LEN)
                .ok_or(VendorError::LengthOverflow {
                    field: "auction records and suffix",
                })?;
        reader.require_remaining(required)?;

        let mut items = Vec::new();
        items
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| VendorError::Allocation { source })?;
        for _ in 0..count {
            items.push(AuctionItem::new(
                Guid::new(reader.read_u64_le()?),
                reader.read_u32_le()?,
            ));
        }
        let value = Self::try_new(
            auctioneer,
            items,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
        )?;
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns count conversion or checked-size overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, VendorError> {
        self.checked_item_count()?;
        self.items
            .len()
            .checked_mul(ITEM_WIRE_LEN)
            .and_then(|length| FIXED_WIRE_LEN.checked_add(length))
            .ok_or(VendorError::LengthOverflow {
                field: "auction listing body",
            })
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns size, allocation, or shared writer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let count = self.checked_item_count()?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        writer.write_u32_le(count)?;
        for item in &self.items {
            writer.write_u64_le(item.guid.value())?;
            writer.write_u32_le(item.count)?;
        }
        writer.write_u32_le(self.starting_bid)?;
        writer.write_u32_le(self.buyout)?;
        writer.write_u32_le(self.auction_duration_in_minutes)?;
        Ok(writer.finish())
    }

    fn checked_item_count(&self) -> Result<u32, VendorError> {
        u32::try_from(self.items.len()).map_err(|_| VendorError::CountTooLargeU32 {
            field: "auction items",
            count: self.items.len(),
            maximum: u32::MAX,
        })
    }
}
