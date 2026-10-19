//! `CMSG_ITEM_NAME_QUERY` (C→S, opcode 0x02C4).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Item-name request: raw u32 item entry followed by full eight-byte GUID.
///
/// Exactly 12 bytes. No content lookup or nonzero-GUID policy is imposed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgItemNameQuery {
    /// Raw item entry ID.
    pub item_id: u32,
    /// Full GUID encoded after entry ID.
    pub guid: Guid,
}

impl CmsgItemNameQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02C4;

    /// Decodes complete body, without modifying input or caller state.
    ///
    /// # Errors
    ///
    /// Returns truncation or trailing-byte error.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let item_id = reader.read_u32_le()?;
        let guid = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { item_id, guid })
    }

    /// Returns exact body length, 12 bytes.
    ///
    /// # Errors
    ///
    /// Infallible for validated fields.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(12)
    }

    /// Encodes into privately reserved storage; failure exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns typed output reservation/write error.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
