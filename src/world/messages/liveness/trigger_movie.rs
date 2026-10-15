//! Wire message: `SMSG_TRIGGER_MOVIE` (S→C, opcode 0x0464).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Movie identifier, exactly one little-endian u32 (4 body bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTriggerMovie {
    movie_id: u32,
}

impl SmsgTriggerMovie {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0464;
    /// Constructs a movie trigger without checking content membership.
    ///
    /// # Errors
    ///
    /// Currently infallible: all movie identifier words are representable.
    pub const fn try_new(movie_id: u32) -> Result<Self, LivenessError> {
        Ok(Self { movie_id })
    }
    /// Returns the full movie identifier.
    #[must_use]
    pub const fn movie_id(&self) -> u32 {
        self.movie_id
    }
    /// Decodes exactly one movie identifier, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self {
            movie_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }
    /// Returns the exact body size (4).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LivenessError> {
        Ok(4)
    }
    /// Encodes the identifier into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.movie_id)?;
        Ok(writer.finish())
    }
}
