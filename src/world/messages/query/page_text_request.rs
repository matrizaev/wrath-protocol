//! Wire message: `CMSG_PAGE_TEXT_QUERY` (C→S, opcode 0x005A).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Page key followed by full eight-byte little-endian item GUID (12 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPageTextQuery {
    page_id: u32,
    guid: Guid,
}

impl CmsgPageTextQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x005A;

    /// Constructs request; content lookup and GUID ownership are caller policy.
    ///
    /// # Errors
    ///
    /// All input words are representable; currently infallible.
    pub const fn try_new(page_id: u32, guid: Guid) -> Result<Self, QueryError> {
        Ok(Self { page_id, guid })
    }

    /// Returns raw page key.
    #[must_use]
    pub const fn page_id(&self) -> u32 {
        self.page_id
    }

    /// Returns full GUID (including zero).
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes complete 12-byte body; failure leaves input untouched.
    ///
    /// # Errors
    ///
    /// Returns read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self {
            page_id: reader.read_u32_le()?,
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body size (12).
    ///
    /// # Errors
    ///
    /// Fixed-size message cannot fail size computation.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(12)
    }

    /// Encodes body into owned output; failed reservation exposes no prefix.
    ///
    /// # Errors
    ///
    /// Returns write error if allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u32_le(self.page_id)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
