//! Chat-ignored report (`CMSG_CHAT_IGNORED`, opcode `0x0225`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Reports a chat sender using full GUID and one unvalidated metadata octet.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgChatIgnored {
    /// Full reported GUID.
    pub guid: Guid,
    /// Raw trailing metadata byte.
    pub unknown: u8,
}

impl CmsgChatIgnored {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0225;

    /// Decodes `guid:u64, unknown:u8`.
    ///
    /// Native `CGChat::SendIgnoredResponse` writes both fields. This overrides
    /// the pinned wowm 1.12 GUID-only layout; `AzerothCore` and Wrath wowm also
    /// include the trailing octet.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::new(reader.read_u64_le()?),
            unknown: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes full GUID followed by raw metadata byte.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}
