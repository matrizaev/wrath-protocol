use super::{AuctionError, auction_count_u32, auction_length_overflow};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server owner-list request (`0x0259`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionListOwnerItems {
    /// Full auctioneer GUID.
    pub auctioneer: Guid,
    /// Starting list offset.
    pub list_start_item: u32,
}

impl CmsgAuctionListOwnerItems {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0259;

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self {
            auctioneer: Guid::new(reader.read_u64_le()?),
            list_start_item: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// This fixed-width layout has no length failure; result is always `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        Ok(12)
    }

    /// Encodes the request without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        writer.write_u32_le(self.list_start_item)?;
        Ok(writer.finish())
    }
}

/// Client-to-server bid request (`0x025A`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionPlaceBid {
    /// Full auctioneer GUID.
    pub auctioneer: Guid,
    /// Auction identifier.
    pub auction_id: u32,
    /// Raw bid amount.
    pub price: u32,
}

impl CmsgAuctionPlaceBid {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x025A;

    /// Decodes one complete 16-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self {
            auctioneer: Guid::new(reader.read_u64_le()?),
            auction_id: reader.read_u32_le()?,
            price: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// This fixed-width layout has no length failure; result is always `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        Ok(16)
    }

    /// Encodes the request without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        writer.write_u32_le(self.auction_id)?;
        writer.write_u32_le(self.price)?;
        Ok(writer.finish())
    }
}

/// Client-to-server bidder-list request (`0x0264`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionListBidderItems {
    /// Full auctioneer GUID.
    pub auctioneer: Guid,
    /// Starting page word.
    pub start_from_page: u32,
    /// Auction identifiers the client previously marked outbid.
    pub outbid_item_ids: Vec<u32>,
}

impl CmsgAuctionListBidderItems {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0264;

    /// Decodes one complete request; count feasibility is checked before reserve.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let auctioneer = Guid::new(reader.read_u64_le()?);
        let start_from_page = reader.read_u32_le()?;
        let count = reader.read_u32_le()?;
        let count = usize::try_from(count).map_err(|_| AuctionError::LengthOverflow {
            field: "outbid_item_ids count conversion",
        })?;
        let byte_len = count
            .checked_mul(4)
            .ok_or_else(|| auction_length_overflow("outbid_item_ids"))?;
        reader.require_remaining(byte_len)?;
        let mut outbid_item_ids = Vec::new();
        outbid_item_ids
            .try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            outbid_item_ids.push(reader.read_u32_le()?);
        }
        reader.finish()?;
        Ok(Self {
            auctioneer,
            start_from_page,
            outbid_item_ids,
        })
    }

    /// Returns exact request body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        auction_count_u32("outbid_item_ids", self.outbid_item_ids.len())?;
        let ids_len = self
            .outbid_item_ids
            .len()
            .checked_mul(4)
            .ok_or_else(|| auction_length_overflow("outbid_item_ids"))?;
        16_usize
            .checked_add(ids_len)
            .ok_or_else(|| auction_length_overflow("CMSG_AUCTION_LIST_BIDDER_ITEMS body"))
    }

    /// Encodes the request with a count derived from `outbid_item_ids`.
    ///
    /// # Errors
    /// Returns count-width, output allocation, or checked-size errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let count = auction_count_u32("outbid_item_ids", self.outbid_item_ids.len())?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        writer.write_u32_le(self.start_from_page)?;
        writer.write_u32_le(count)?;
        for id in &self.outbid_item_ids {
            writer.write_u32_le(*id)?;
        }
        Ok(writer.finish())
    }
}

/// Client-to-server pending-sales request (`0x048F`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionListPendingSales {
    /// Full auctioneer GUID.
    pub auctioneer: Guid,
}

impl CmsgAuctionListPendingSales {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x048F;

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self {
            auctioneer: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// This fixed-width layout has no length failure; result is always `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        Ok(8)
    }

    /// Encodes the request without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        Ok(writer.finish())
    }
}
