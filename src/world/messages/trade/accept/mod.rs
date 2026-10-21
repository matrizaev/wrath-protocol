//! Wire message: `CMSG_ACCEPT_TRADE` (C→S, opcode `0x011A`).

use super::TradeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Trade acceptance request with native client state-index word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAcceptTrade {
    /// Raw `m_playerTrade.m_stateIndex[1]` value written by build 12340.
    pub state_index: u32,
}

impl CmsgAcceptTrade {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x011A;

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        let mut reader = Reader::new(input);
        let value = Self {
            state_index: reader.read_u32_le()?,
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

    /// Encodes the raw state-index word.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.state_index)?;
        Ok(writer.finish())
    }
}
