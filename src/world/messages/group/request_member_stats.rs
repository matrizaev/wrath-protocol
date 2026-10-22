//! Party-member-stat request body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request for one party member's stats
/// (`CMSG_REQUEST_PARTY_MEMBER_STATS`, C→S, opcode `0x027F`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRequestPartyMemberStats {
    /// Full target GUID.
    pub target: Guid,
}

impl CmsgRequestPartyMemberStats {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x027F;

    /// Decodes exactly one full GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            target: Guid::read_full(&mut reader)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes one full GUID in little-endian byte order.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
