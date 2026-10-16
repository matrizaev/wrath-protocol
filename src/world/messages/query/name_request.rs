//! `CMSG_NAME_QUERY`: full GUID, not packed GUID.

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client name lookup; eight-byte little-endian GUID body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgNameQuery {
    guid: Guid,
}

impl CmsgNameQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0050;

    /// Constructs lookup without imposing character-existence policy.
    ///
    /// # Errors
    ///
    /// All GUID values are representable; currently infallible.
    pub const fn try_new(guid: Guid) -> Result<Self, QueryError> {
        Ok(Self { guid })
    }

    /// Returns full GUID, including zero.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes complete eight-byte body; failed reads leave input untouched.
    ///
    /// # Errors
    ///
    /// Rejects truncated and trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self {
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact eight-byte body size.
    ///
    /// # Errors
    ///
    /// Fixed-size message cannot fail size calculation.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(8)
    }

    /// Encodes into owned output; failed reservation exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns write error on allocation failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
