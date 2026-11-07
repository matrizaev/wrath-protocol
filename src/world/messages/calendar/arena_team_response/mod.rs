//! `SMSG_CALENDAR_ARENA_TEAM` (S→C, opcode `0x0439`).

use super::common::{add_len, count_u32, read_count, records_vec};
use super::{CalendarError, CalendarMember};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Arena-team member list returned by a calendar arena-team request.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarArenaTeam {
    /// Member records; count is derived from this vector.
    pub members: Vec<CalendarMember>,
}

impl SmsgCalendarArenaTeam {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0439;

    /// Decodes the counted packed-GUID/level list.
    ///
    /// # Errors
    /// Returns truncation, count, allocation, primitive, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let count = read_count(reader, "arena calendar members", 2, 0)?;
        let mut members = records_vec(count, "arena calendar members")?;
        for _ in 0..count {
            members.push(CalendarMember {
                character: Guid::read_packed(reader)?,
                level: reader.read_u8()?,
            });
        }
        Ok(Self { members })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        count_u32(self.members.len(), "arena calendar members")?;
        let mut length = 4;
        for member in &self.members {
            length = add_len(
                length,
                member.character.encoded_packed_len(),
                "arena calendar member",
            )?;
            length = add_len(length, 1, "arena calendar member level")?;
        }
        Ok(length)
    }

    /// Encodes the counted member list.
    ///
    /// # Errors
    /// Returns count-width, primitive, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count_u32(self.members.len(), "arena calendar members")?)?;
        for member in &self.members {
            member.character.write_packed(&mut writer)?;
            writer.write_u8(member.level)?;
        }
        Ok(writer.finish())
    }
}
