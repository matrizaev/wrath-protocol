use super::types::{AUCTION_ENTRY_WIRE_SIZE, AuctionEntry};
use super::{AuctionError, auction_count_u32, auction_length_overflow};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

fn list_body_len(auctions: &[AuctionEntry]) -> Result<usize, AuctionError> {
    auction_count_u32("auctions", auctions.len())?;
    auctions
        .len()
        .checked_mul(AUCTION_ENTRY_WIRE_SIZE)
        .and_then(|entries_len| entries_len.checked_add(12))
        .ok_or_else(|| auction_length_overflow("auction list body"))
}

fn read_list(input: &[u8]) -> Result<(Vec<AuctionEntry>, u32, u32), AuctionError> {
    let mut reader = Reader::new(input);
    let value = read_list_from_reader(&mut reader)?;
    reader.finish()?;
    Ok(value)
}

fn read_list_from_reader(
    reader: &mut Reader<'_>,
) -> Result<(Vec<AuctionEntry>, u32, u32), AuctionError> {
    let wire_count = reader.read_u32_le()?;
    let count = usize::try_from(wire_count).map_err(|_| AuctionError::LengthOverflow {
        field: "auction list count conversion",
    })?;
    let entries_len = count
        .checked_mul(AUCTION_ENTRY_WIRE_SIZE)
        .ok_or_else(|| auction_length_overflow("auction list entries"))?;
    let required = entries_len
        .checked_add(8)
        .ok_or_else(|| auction_length_overflow("auction list suffix"))?;
    reader.require_remaining(required)?;
    let mut auctions = Vec::new();
    auctions
        .try_reserve_exact(count)
        .map_err(|source| crate::codec::ReadError::Allocation { source })?;
    for _ in 0..count {
        auctions.push(AuctionEntry::read(reader)?);
    }
    let total_amount_of_auctions = reader.read_u32_le()?;
    let auction_search_delay_ms = reader.read_u32_le()?;
    Ok((auctions, total_amount_of_auctions, auction_search_delay_ms))
}

fn write_list(
    auctions: &[AuctionEntry],
    total_amount_of_auctions: u32,
    auction_search_delay_ms: u32,
) -> Result<Vec<u8>, AuctionError> {
    let count = auction_count_u32("auctions", auctions.len())?;
    let mut writer = Writer::with_capacity(list_body_len(auctions)?)?;
    writer.write_u32_le(count)?;
    for auction in auctions {
        auction.write(&mut writer)?;
    }
    writer.write_u32_le(total_amount_of_auctions)?;
    writer.write_u32_le(auction_search_delay_ms)?;
    Ok(writer.finish())
}

/// Server-to-client public search-list result (`0x025C`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionListResult {
    /// Entries present in this result page.
    pub auctions: Vec<AuctionEntry>,
    /// Total matching auction count; distinct from `auctions.len()`.
    pub total_amount_of_auctions: u32,
    /// Search delay in exact milliseconds.
    pub auction_search_delay_ms: u32,
}

impl SmsgAuctionListResult {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x025C;

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        let (auctions, total_amount_of_auctions, auction_search_delay_ms) =
            read_list_from_reader(reader)?;
        Ok(Self {
            auctions,
            total_amount_of_auctions,
            auction_search_delay_ms,
        })
    }

    /// Decodes one complete result body.
    ///
    /// The u32 entry count is checked against remaining bytes before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, arithmetic, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let (auctions, total_amount_of_auctions, auction_search_delay_ms) = read_list(input)?;
        Ok(Self {
            auctions,
            total_amount_of_auctions,
            auction_search_delay_ms,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        list_body_len(&self.auctions)
    }

    /// Encodes entries, total count, and delay without a frame header.
    ///
    /// # Errors
    /// Returns count-width, allocation, or checked-size errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        write_list(
            &self.auctions,
            self.total_amount_of_auctions,
            self.auction_search_delay_ms,
        )
    }
}

/// Server-to-client owner-list result (`0x025D`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionOwnerListResult {
    /// Entries present in this result page.
    pub auctions: Vec<AuctionEntry>,
    /// Total matching auction count; distinct from `auctions.len()`.
    pub total_amount_of_auctions: u32,
    /// Search delay in exact milliseconds.
    pub auction_search_delay_ms: u32,
}

impl SmsgAuctionOwnerListResult {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x025D;

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        let (auctions, total_amount_of_auctions, auction_search_delay_ms) =
            read_list_from_reader(reader)?;
        Ok(Self {
            auctions,
            total_amount_of_auctions,
            auction_search_delay_ms,
        })
    }

    /// Decodes one complete result body, checking count feasibility before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, arithmetic, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let (auctions, total_amount_of_auctions, auction_search_delay_ms) = read_list(input)?;
        Ok(Self {
            auctions,
            total_amount_of_auctions,
            auction_search_delay_ms,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        list_body_len(&self.auctions)
    }

    /// Encodes entries, total count, and delay without a frame header.
    ///
    /// # Errors
    /// Returns count-width, allocation, or checked-size errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        write_list(
            &self.auctions,
            self.total_amount_of_auctions,
            self.auction_search_delay_ms,
        )
    }
}

/// Server-to-client bidder-list result (`0x0265`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionBidderListResult {
    /// Entries present in this result page.
    pub auctions: Vec<AuctionEntry>,
    /// Total matching auction count; distinct from `auctions.len()`.
    pub total_amount_of_auctions: u32,
    /// Search delay in exact milliseconds.
    pub auction_search_delay_ms: u32,
}

impl SmsgAuctionBidderListResult {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0265;

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        let (auctions, total_amount_of_auctions, auction_search_delay_ms) =
            read_list_from_reader(reader)?;
        Ok(Self {
            auctions,
            total_amount_of_auctions,
            auction_search_delay_ms,
        })
    }

    /// Decodes one complete result body, checking count feasibility before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, arithmetic, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let (auctions, total_amount_of_auctions, auction_search_delay_ms) = read_list(input)?;
        Ok(Self {
            auctions,
            total_amount_of_auctions,
            auction_search_delay_ms,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        list_body_len(&self.auctions)
    }

    /// Encodes entries, total count, and delay without a frame header.
    ///
    /// # Errors
    /// Returns count-width, allocation, or checked-size errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        write_list(
            &self.auctions,
            self.total_amount_of_auctions,
            self.auction_search_delay_ms,
        )
    }
}
