//! Group-assistant designation request body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client assistant-leader request (`CMSG_GROUP_ASSISTANT_LEADER`, C→S,
/// opcode `0x028F`). The body contains one full GUID and one raw byte.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupAssistantLeader {
    /// Full target GUID.
    pub target: Guid,
    /// Raw set/clear byte; native sender writes 0 or 1.
    pub set_assistant: u8,
}

impl CmsgGroupAssistantLeader {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x028F;

    /// Decodes exactly one full GUID and one byte.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            target: Guid::read_full(&mut reader)?,
            set_assistant: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact nine-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes full little-endian GUID and raw set/clear byte.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        writer.write_u8(self.set_assistant)?;
        Ok(writer.finish())
    }
}
