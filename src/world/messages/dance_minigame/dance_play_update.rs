//! `SMSG_PLAY_DANCE` (S→C, opcode `0x044C`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server dance playback state.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayDance {
    /// Full player GUID.
    pub guid: Guid,
    /// Signed dance identifier.
    pub dance_id: i32,
    /// Raw playback start word.
    pub start: u32,
    /// Raw playback seed.
    pub seed: u32,
    /// Raw version word.
    pub version: u32,
}

impl SmsgPlayDance {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x044C;
    /// Decodes full GUID and four ordered words.
    ///
    /// # Errors
    /// Returns a typed error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DanceMinigameError> {
        Ok(Self {
            guid: Guid::read_full(reader)?,
            dance_id: reader.read_i32_le()?,
            start: reader.read_u32_le()?,
            seed: reader.read_u32_le()?,
            version: reader.read_u32_le()?,
        })
    }
    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        24
    }
    /// Encodes the fixed 24-byte state.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_i32_le(self.dance_id)?;
        writer.write_u32_le(self.start)?;
        writer.write_u32_le(self.seed)?;
        writer.write_u32_le(self.version)?;
        Ok(writer.finish())
    }
}
