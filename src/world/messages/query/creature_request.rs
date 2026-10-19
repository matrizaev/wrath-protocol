//! Wire message: `CMSG_CREATURE_QUERY` (C→S, opcode 0x0060).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Creature template entry and full little-endian GUID (12 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCreatureQuery {
    /// Raw creature-template entry ID.
    pub entry_id: u32,
    /// Full GUID, including zero.
    pub guid: Guid,
}

impl CmsgCreatureQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0060;

    /// Decodes exactly 12 body bytes; failure leaves input untouched.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self {
            entry_id: reader.read_u32_le()?,
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns the exact body length (12).
    ///
    /// # Errors
    ///
    /// Fixed-size body cannot fail size computation.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(12)
    }

    /// Encodes into owned output; failure exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns a write error if allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u32_le(self.entry_id)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
