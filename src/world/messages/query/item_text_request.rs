//! Wire message: `CMSG_ITEM_TEXT_QUERY` (C→S, opcode 0x0243).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Item text request: full little-endian item GUID (eight bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgItemTextQuery {
    guid: Guid,
}

impl CmsgItemTextQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0243;

    /// Constructs a request without item existence or ownership restrictions.
    ///
    /// # Errors
    ///
    /// All GUID words are representable; currently infallible.
    pub const fn try_new(guid: Guid) -> Result<Self, QueryError> {
        Ok(Self { guid })
    }

    /// Returns the full item GUID, including zero.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly eight body bytes; failure leaves input untouched.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self {
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns the exact body length (eight).
    ///
    /// # Errors
    ///
    /// Fixed-size body cannot fail size computation.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(8)
    }

    /// Encodes into owned output; failure exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns a write error if allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
