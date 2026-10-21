//! Wire message: `CMSG_INITIATE_TRADE` (C→S, opcode `0x0116`).

use super::TradeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Trade invitation request with a full, little-endian target GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgInitiateTrade {
    /// Target player GUID; encoded as an uncompressed u64.
    pub target: Guid,
}

impl CmsgInitiateTrade {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0116;

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        let mut reader = Reader::new(input);
        let value = Self {
            target: Guid::new(reader.read_u64_le()?),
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
        Ok(8)
    }

    /// Encodes the full GUID without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
