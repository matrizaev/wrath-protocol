use super::AuctionError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Server-to-client bidder notification (`0x025E`), exactly 32 native bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionBidderNotification {
    /// Raw auction-house selector.
    pub auction_house: u32,
    /// Auction identifier.
    pub auction_id: u32,
    /// Full bidder GUID.
    pub bidder: Guid,
    /// Raw current bid value used by native client for won/outbid branch.
    pub bid_sum: u32,
    /// Raw minimum-increment word.
    pub minimum_increment: u32,
    /// Item template identifier.
    pub item_template: u32,
    /// Raw random-property identifier bits.
    pub item_random_property_id: u32,
}

impl SmsgAuctionBidderNotification {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x025E;

    /// Decodes one complete 32-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        Ok(Self {
            auction_house: reader.read_u32_le()?,
            auction_id: reader.read_u32_le()?,
            bidder: Guid::new(reader.read_u64_le()?),
            bid_sum: reader.read_u32_le()?,
            minimum_increment: reader.read_u32_le()?,
            item_template: reader.read_u32_le()?,
            item_random_property_id: reader.read_u32_le()?,
        })
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// This fixed-width layout has no length failure; result is always `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        Ok(32)
    }

    /// Encodes fields without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.auction_house)?;
        writer.write_u32_le(self.auction_id)?;
        writer.write_u64_le(self.bidder.value())?;
        writer.write_u32_le(self.bid_sum)?;
        writer.write_u32_le(self.minimum_increment)?;
        writer.write_u32_le(self.item_template)?;
        writer.write_u32_le(self.item_random_property_id)?;
        Ok(writer.finish())
    }
}

/// Server-to-client owner notification (`0x025F`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionOwnerNotification {
    /// Auction identifier.
    pub auction_id: u32,
    /// Raw current bid.
    pub bid: u32,
    /// Raw outbid/minimum-increment word.
    pub auction_out_bid: u32,
    /// Full bidder GUID.
    pub bidder: Guid,
    /// Item template identifier.
    pub item_id: u32,
    /// Raw random-property identifier bits.
    pub item_random_property_id: u32,
    /// Exact IEEE-754 f32 bits for the native time-left field.
    pub time_left_bits: F32Bits,
}

impl SmsgAuctionOwnerNotification {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x025F;

    /// Decodes one complete 32-byte body while preserving float bits.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        Ok(Self {
            auction_id: reader.read_u32_le()?,
            bid: reader.read_u32_le()?,
            auction_out_bid: reader.read_u32_le()?,
            bidder: Guid::new(reader.read_u64_le()?),
            item_id: reader.read_u32_le()?,
            item_random_property_id: reader.read_u32_le()?,
            time_left_bits: F32Bits::from_bits(reader.read_u32_le()?),
        })
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// This fixed-width layout has no length failure; result is always `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        Ok(32)
    }

    /// Encodes fields without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.auction_id)?;
        writer.write_u32_le(self.bid)?;
        writer.write_u32_le(self.auction_out_bid)?;
        writer.write_u64_le(self.bidder.value())?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_random_property_id)?;
        writer.write_u32_le(self.time_left_bits.bits())?;
        Ok(writer.finish())
    }
}

/// Server-to-client auction-removed notification (`0x028D`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionRemovedNotification {
    /// Auction identifier used by the native client to remove the listing.
    pub auction_id: u32,
    /// Item template identifier used for item-name display.
    pub item_template: u32,
    /// Raw random-property identifier bits.
    pub random_property_id: u32,
}

impl SmsgAuctionRemovedNotification {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x028D;

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        Ok(Self {
            auction_id: reader.read_u32_le()?,
            item_template: reader.read_u32_le()?,
            random_property_id: reader.read_u32_le()?,
        })
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// This fixed-width layout has no length failure; result is always `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        Ok(12)
    }

    /// Encodes fields without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.auction_id)?;
        writer.write_u32_le(self.item_template)?;
        writer.write_u32_le(self.random_property_id)?;
        Ok(writer.finish())
    }
}
