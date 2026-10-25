//! `CMSG_CALENDAR_ARENA_TEAM` (C→S, opcode `0x042C`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Request for one raw arena-team identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarArenaTeam {
    /// Raw arena-team ID.
    pub arena_team_id: u32,
}

impl CmsgCalendarArenaTeam {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x042C;

    /// Decodes one little-endian u32 arena-team ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            arena_team_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(4)
    }

    /// Encodes the arena-team ID.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.arena_team_id)?;
        Ok(writer.finish())
    }
}
