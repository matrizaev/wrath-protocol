//! Wire message: `CMSG_ITEM_QUERY_SINGLE` (C→S, opcode 0x0056).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Item template request: one little-endian u32 entry (four bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgItemQuerySingle {
    item_id: u32,
}

impl CmsgItemQuerySingle {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0056;

    /// Constructs a request without content lookup restrictions.
    ///
    /// # Errors
    ///
    /// All u32 entries are representable; currently infallible.
    pub const fn try_new(item_id: u32) -> Result<Self, QueryError> {
        Ok(Self { item_id })
    }

    /// Returns the raw item template entry.
    #[must_use]
    pub const fn item_id(&self) -> u32 {
        self.item_id
    }

    /// Decodes exactly four body bytes; failure leaves input untouched.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self {
            item_id: reader.read_u32_le()?,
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
        writer.write_u32_le(self.item_id)?;
        Ok(writer.finish())
    }
}
