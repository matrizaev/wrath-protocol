//! `CMSG_AREA_SPIRIT_HEALER_QUERY` (C→S, opcode 0x02E2): full GUID.

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Spirit-healer availability request; full eight-byte little-endian GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAreaSpiritHealerQuery {
    guid: Guid,
}

impl CmsgAreaSpiritHealerQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02E2;

    /// Constructs request without validating game-content eligibility.
    ///
    /// # Errors
    ///
    /// Infallible: zero and all other GUIDs are representable.
    pub const fn try_new(guid: Guid) -> Result<Self, QueryError> {
        Ok(Self { guid })
    }

    /// Returns full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes complete eight-byte body without modifying input.
    ///
    /// # Errors
    ///
    /// Rejects truncation and trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let result = Self {
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(result)
    }

    /// Returns exact body length, eight bytes.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(8)
    }

    /// Encodes privately allocated body; failure exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns write error on allocation or append failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
