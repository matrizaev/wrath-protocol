//! Wire message: `CMSG_UNACCEPT_TRADE` (C→S, opcode `0x011B`).

use super::TradeError;
use crate::codec::reader::Reader;

/// Empty request withdrawing the client's trade acceptance.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUnacceptTrade;

impl CmsgUnacceptTrade {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x011B;

    /// Decodes exactly an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for any nonempty body.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns the exact body length.
    ///
    /// # Errors
    /// The fixed-width length is always representable.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, TradeError> {
        Ok(0)
    }

    /// Encodes an empty body without allocating.
    ///
    /// # Errors
    /// This operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        Ok(Vec::new())
    }
}
