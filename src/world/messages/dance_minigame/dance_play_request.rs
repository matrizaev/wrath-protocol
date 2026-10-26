//! `CMSG_PLAY_DANCE` (C→S, opcode `0x044B`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request with two uninterpreted raw words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPlayDance {
    /// Raw dance identifier.
    pub dance_id: u32,
    /// Raw trailing unknown word.
    pub unknown: u32,
}

impl CmsgPlayDance {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x044B;

    /// Decodes two little-endian words.
    ///
    /// # Errors
    /// Returns a typed error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let value = Self {
            dance_id: reader.read_u32_le()?,
            unknown: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }
    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }
    /// Encodes two little-endian words.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.dance_id)?;
        writer.write_u32_le(self.unknown)?;
        Ok(writer.finish())
    }
}
