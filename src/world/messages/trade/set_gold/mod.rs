//! Wire message: `CMSG_SET_TRADE_GOLD` (C→S, opcode `0x011F`).

use super::TradeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Request to set the raw u32 amount of trade currency.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetTradeGold {
    /// Raw gold amount.
    pub gold: u32,
}

impl CmsgSetTradeGold {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x011F;

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        let mut reader = Reader::new(input);
        let value = Self {
            gold: reader.read_u32_le()?,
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
        Ok(4)
    }

    /// Encodes the raw little-endian gold word.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.gold)?;
        Ok(writer.finish())
    }
}
