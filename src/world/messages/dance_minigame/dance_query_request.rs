//! `CMSG_DANCE_QUERY` (C→S, opcode `0x0451`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Signed raw DBC/cache key sent by the client dance query.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDanceQuery {
    /// Raw signed dance identifier.
    pub dance_id: i32,
}

impl CmsgDanceQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0451;
    /// Decodes one signed little-endian identifier.
    ///
    /// # Errors
    /// Returns a typed error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let value = Self {
            dance_id: reader.read_i32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }
    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }
    /// Encodes one signed little-endian identifier.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_i32_le(self.dance_id)?;
        Ok(writer.finish())
    }
}
