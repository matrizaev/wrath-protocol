//! Wire message: `CMSG_CORPSE_MAP_POSITION_QUERY` (C→S, opcode 0x04B6).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Corpse map-position request: one uninterpreted LE u32 (four bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCorpseMapPositionQuery {
    unknown: u32,
}

impl CmsgCorpseMapPositionQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04B6;

    /// Constructs a request preserving every input bit.
    ///
    /// # Errors
    ///
    /// All u32 words are representable; currently infallible.
    pub const fn try_new(unknown: u32) -> Result<Self, QueryError> {
        Ok(Self { unknown })
    }

    /// Returns the uninterpreted request word.
    #[must_use]
    pub const fn unknown(&self) -> u32 {
        self.unknown
    }

    /// Decodes exactly four body bytes; failure leaves input untouched.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self {
            unknown: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns the exact body length (four).
    ///
    /// # Errors
    ///
    /// Fixed-size body cannot fail size computation.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(4)
    }

    /// Encodes into owned output; failure exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns a write error if allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.unknown)?;
        Ok(writer.finish())
    }
}
