//! Wire message: `CMSG_CLEAR_TRADE_ITEM` (C→S, opcode `0x011E`).

use super::TradeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Request to clear one raw trade-slot index.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgClearTradeItem {
    /// Raw trade-slot octet.
    pub trade_slot: u8,
}

impl CmsgClearTradeItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x011E;

    /// Decodes one complete one-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        let mut reader = Reader::new(input);
        let value = Self {
            trade_slot: reader.read_u8()?,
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
        Ok(1)
    }

    /// Encodes the raw slot octet.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.trade_slot)?;
        Ok(writer.finish())
    }
}
