//! `SMSG_ACHIEVEMENT_EARNED` (S→C, opcode `0x0468`).

use super::AchievementError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, PackedCalendarTime};

/// Achievement-earned notification body.
///
/// Wire layout: packed player GUID, `u32` achievement ID, raw packed-calendar
/// `u32`, and raw `u32` trailing flag. Native treats the trailing word as a
/// truth value; codec preserves all bits.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAchievementEarned {
    /// Player whose achievement was earned.
    pub player: Guid,
    /// Raw achievement ID.
    pub achievement_id: u32,
    /// Raw packed calendar word.
    pub completed_at: PackedCalendarTime,
    /// Raw trailing flag word.
    pub flags: u32,
}

impl SmsgAchievementEarned {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0468;

    /// Decodes exactly one complete notification body.
    ///
    /// # Errors
    /// Returns a typed reader, packed-GUID, or trailing-byte failure. No
    /// caller-owned state is mutated.
    pub fn decode_body(input: &[u8]) -> Result<Self, AchievementError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AchievementError> {
        Ok(Self {
            player: Guid::read_packed(reader)?,
            achievement_id: reader.read_u32_le()?,
            completed_at: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            flags: reader.read_u32_le()?,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns [`AchievementError::LengthOverflow`] if checked size arithmetic
    /// exceeds platform capacity.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        self.player
            .encoded_packed_len()
            .checked_add(12)
            .ok_or(AchievementError::LengthOverflow {
                field: "SMSG_ACHIEVEMENT_EARNED body",
            })
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or writer errors. Failed output is
    /// local and no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, AchievementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.player.write_packed(&mut writer)?;
        writer.write_u32_le(self.achievement_id)?;
        writer.write_u32_le(self.completed_at.bits())?;
        writer.write_u32_le(self.flags)?;
        Ok(writer.finish())
    }
}
