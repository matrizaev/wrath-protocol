//! Wire message: `CMSG_AUCTION_REMOVE_ITEM` (C→S, opcode 0x0257).

use super::MovementControlError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Auction cancellation request, exactly twelve little-endian body bytes.
///
/// Full auctioneer GUID precedes a u32 auction ID. No count or optional tail.
/// Ownership, funds, interaction and auction existence are caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionRemoveItem {
    auctioneer: Guid,
    auction_id: u32,
}

impl CmsgAuctionRemoveItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0257;

    /// Constructs independent full-GUID and auction-ID fields in wire order.
    ///
    /// # Errors
    ///
    /// Currently infallible: every field value is structurally representable.
    pub const fn try_new(auctioneer: Guid, auction_id: u32) -> Result<Self, MovementControlError> {
        Ok(Self {
            auctioneer,
            auction_id,
        })
    }

    /// Returns the auctioneer's complete GUID.
    pub const fn auctioneer(&self) -> Guid {
        self.auctioneer
    }

    /// Returns the full-width auction ID without content lookup.
    #[must_use]
    pub const fn auction_id(&self) -> u32 {
        self.auction_id
    }

    /// Decodes exactly GUID then ID; input remains unchanged on failure.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self {
            auctioneer: Guid::new(reader.read_u64_le()?),
            auction_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact body size (12).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(12)
    }

    /// Encodes GUID then ID into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial bytes or changing state.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.auctioneer.value())?;
        writer.write_u32_le(self.auction_id)?;
        Ok(writer.finish())
    }
}
