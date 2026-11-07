use super::AuctionError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server `MSG_AUCTION_HELLO` body (`0x0255`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionHello {
    /// Full auctioneer GUID.
    pub auctioneer: Guid,
}

impl CmsgAuctionHello {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0255;

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns a typed truncation or trailing-byte error.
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

    /// Encodes the full auctioneer GUID without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        Ok(writer.finish())
    }
}

/// Server-to-client `MSG_AUCTION_HELLO` body (`0x0255`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionHello {
    /// Full auctioneer GUID.
    pub auctioneer: Guid,
    /// Raw auction-house selector word.
    pub auction_house: u32,
    /// Raw enabled byte; native client branches on zero versus nonzero.
    pub auction_house_enabled: u8,
}

impl SmsgAuctionHello {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0255;

    /// Decodes one complete 13-byte body.
    ///
    /// # Errors
    /// Returns a typed truncation or trailing-byte error.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        Ok(Self {
            auctioneer: Guid::new(reader.read_u64_le()?),
            auction_house: reader.read_u32_le()?,
            auction_house_enabled: reader.read_u8()?,
        })
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// This fixed-width layout has no length failure; result is always `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        Ok(13)
    }

    /// Encodes fields without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        writer.write_u32_le(self.auction_house)?;
        writer.write_u8(self.auction_house_enabled)?;
        Ok(writer.finish())
    }
}
