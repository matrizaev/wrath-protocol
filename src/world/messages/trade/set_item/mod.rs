//! Wire message: `CMSG_SET_TRADE_ITEM` (C→S, opcode `0x011D`).

use super::TradeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Request to place one inventory location into a trade slot.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetTradeItem {
    /// Raw trade-slot octet.
    pub trade_slot: u8,
    /// Raw bag-index octet.
    pub bag: u8,
    /// Raw inventory-slot octet.
    pub slot: u8,
}

impl CmsgSetTradeItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x011D;

    /// Decodes one complete three-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        let mut reader = Reader::new(input);
        let value = Self {
            trade_slot: reader.read_u8()?,
            bag: reader.read_u8()?,
            slot: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact body length.
    ///
    /// # Errors
    /// The fixed-width length is always representable.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, TradeError> {
        Ok(3)
    }

    /// Encodes all three raw octets in native order.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.trade_slot)?;
        writer.write_u8(self.bag)?;
        writer.write_u8(self.slot)?;
        Ok(writer.finish())
    }
}
