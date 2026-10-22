//! Client text-emote request body.

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server text-emote request (`CMSG_TEXT_EMOTE`, opcode `0x0104`).
///
/// Body is two raw little-endian u32 values followed by one full eight-byte
/// GUID. No emote-catalog or gameplay validation is applied.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTextEmote {
    text_emote: u32,
    emote: u32,
    target: Guid,
}

impl CmsgTextEmote {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0104;

    /// Creates a request preserving raw IDs and full target GUID.
    pub const fn new(text_emote: u32, emote: u32, target: Guid) -> Self {
        Self {
            text_emote,
            emote,
            target,
        }
    }

    /// Returns raw text-emote ID without catalog validation.
    #[must_use]
    pub const fn text_emote(&self) -> u32 {
        self.text_emote
    }

    /// Returns raw emote ID without catalog validation.
    #[must_use]
    pub const fn emote(&self) -> u32 {
        self.emote
    }

    /// Returns full target GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Decodes exactly two u32 values and one full GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self {
            text_emote: reader.read_u32_le()?,
            emote: reader.read_u32_le()?,
            target: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns fixed 16-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        16
    }

    /// Encodes two raw u32 values and the full target GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.text_emote)?;
        writer.write_u32_le(self.emote)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
