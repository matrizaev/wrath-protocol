//! Wire message: `CMSG_NPC_TEXT_QUERY` (C→S, opcode 0x017F).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// NPC text key and full little-endian GUID (12 bytes).
///
/// The corresponding NPC text response belongs to the NPC interaction family.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgNpcTextQuery {
    text_id: u32,
    guid: Guid,
}

impl CmsgNpcTextQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x017F;

    /// Constructs a request without content or ownership restrictions.
    ///
    /// # Errors
    ///
    /// All input words are representable; currently infallible.
    pub const fn try_new(text_id: u32, guid: Guid) -> Result<Self, QueryError> {
        Ok(Self { text_id, guid })
    }

    /// Returns the raw NPC text key.
    #[must_use]
    pub const fn text_id(&self) -> u32 {
        self.text_id
    }

    /// Returns the full GUID, including zero.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly 12 body bytes; failure leaves input untouched.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self {
            text_id: reader.read_u32_le()?,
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
        writer.write_u32_le(self.text_id)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
