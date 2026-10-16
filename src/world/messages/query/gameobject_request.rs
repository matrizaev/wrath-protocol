//! Wire message: `CMSG_GAMEOBJECT_QUERY` (C→S, opcode 0x005E).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Gameobject template entry and full little-endian GUID (12 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGameobjectQuery {
    entry_id: u32,
    guid: Guid,
}

impl CmsgGameobjectQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x005E;

    /// Constructs a request without content or ownership restrictions.
    ///
    /// # Errors
    ///
    /// All input words are representable; currently infallible.
    pub const fn try_new(entry_id: u32, guid: Guid) -> Result<Self, QueryError> {
        Ok(Self { entry_id, guid })
    }

    /// Returns the raw gameobject template entry.
    #[must_use]
    pub const fn entry_id(&self) -> u32 {
        self.entry_id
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
