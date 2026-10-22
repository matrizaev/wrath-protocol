//! Client emote request body.

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client-to-server emote request (`CMSG_EMOTE`, opcode `0x0102`).
///
/// Body preserves one raw little-endian u32 emote ID. No emote-catalog or
/// gameplay validation is applied.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgEmote {
    emote_id: u32,
}

impl CmsgEmote {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0102;

    /// Creates a request preserving raw emote ID.
    pub const fn new(emote_id: u32) -> Self {
        Self { emote_id }
    }

    /// Returns raw emote ID without catalog validation.
    #[must_use]
    pub const fn emote_id(&self) -> u32 {
        self.emote_id
    }

    /// Decodes exactly one little-endian u32 emote ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self {
            emote_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns fixed four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes raw emote ID as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.emote_id)?;
        Ok(writer.finish())
    }
}
