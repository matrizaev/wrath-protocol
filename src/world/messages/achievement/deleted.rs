//! `SMSG_ACHIEVEMENT_DELETED` (S→C, opcode `0x049F`).

use super::AchievementError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Achievement-deletion notification with raw `u32` identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAchievementDeleted {
    /// Raw achievement ID.
    pub achievement_id: u32,
}

impl SmsgAchievementDeleted {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x049F;

    /// Decodes exactly one four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, AchievementError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AchievementError> {
        Ok(Self {
            achievement_id: reader.read_u32_le()?,
        })
    }

    /// Returns exact fixed body length.
    ///
    /// # Errors
    /// This fixed-size length cannot fail; the fallible result matches the world
    /// payload size API.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        Ok(4)
    }

    /// Encodes the raw identifier as little-endian `u32`.
    ///
    /// # Errors
    /// Returns output reservation or writer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, AchievementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.achievement_id)?;
        Ok(writer.finish())
    }
}
