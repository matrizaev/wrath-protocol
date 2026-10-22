//! Filtered-chat notification request (`CMSG_CHAT_FILTERED`, opcode `0x0331`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request carrying the filtered chat target's full GUID.
///
/// Native type-7 chat handling emits this opcode only for a nonzero target and
/// writes exactly one little-endian u64 GUID. This type models body layout; it
/// does not impose chat, group, or moderation policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgChatFiltered {
    target: Guid,
}

impl CmsgChatFiltered {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0331;

    /// Creates a request preserving the full raw target GUID.
    pub const fn new(target: Guid) -> Self {
        Self { target }
    }

    /// Returns target's full GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Decodes one complete eight-byte full-GUID body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::new(Guid::new(reader.read_u64_le()?));
        reader.finish()?;
        Ok(message)
    }

    /// Returns fixed eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes the target as one full little-endian u64 GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
