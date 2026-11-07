//! `SMSG_CALENDAR_EVENT_INVITE_ALERT` (S→C, opcode `0x0440`).

use super::CalendarError;
use super::common::{add_len, c_string_len};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, Guid, PackedCalendarTime, WireCString};

/// Full invitation alert with raw status/rank values.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventInviteAlert {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Event title; native destination capacity is 128 bytes including NUL.
    pub title: WireCString,
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw event flags.
    pub flags: u32,
    /// Raw unsigned event-type word.
    pub event_type: u32,
    /// Signed dungeon/texture identifier.
    pub dungeon_id: i32,
    /// Invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Raw invitation-status byte.
    pub status: u8,
    /// Raw moderator-rank byte.
    pub rank: u8,
    /// Event creator character GUID.
    pub creator: Guid,
    /// Inviting character GUID.
    pub inviter: Guid,
}

impl SmsgCalendarEventInviteAlert {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0440;

    /// Decodes the full alert body.
    ///
    /// # Errors
    /// Returns truncation, string-bound, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let title =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 128, 28)?;
        Ok(Self {
            event_id,
            title,
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            flags: reader.read_u32_le()?,
            event_type: reader.read_u32_le()?,
            dungeon_id: reader.read_i32_le()?,
            invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            status: reader.read_u8()?,
            rank: reader.read_u8()?,
            creator: Guid::read_packed(reader)?,
            inviter: Guid::read_packed(reader)?,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns string-bound or checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        let mut length = add_len(
            34,
            c_string_len(&self.title, "invite-alert title", Some(127))?,
            "invite-alert body",
        )?;
        length = add_len(
            length,
            self.creator.encoded_packed_len(),
            "invite-alert creator",
        )?;
        add_len(
            length,
            self.inviter.encoded_packed_len(),
            "invite-alert inviter",
        )
    }

    /// Encodes the complete alert without narrowing raw selectors.
    ///
    /// # Errors
    /// Returns string-bound, primitive, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.event_id.value())?;
        self.title.write_terminated(&mut writer)?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.flags)?;
        writer.write_u32_le(self.event_type)?;
        writer.write_i32_le(self.dungeon_id)?;
        writer.write_u64_le(self.invite_id.value())?;
        writer.write_u8(self.status)?;
        writer.write_u8(self.rank)?;
        self.creator.write_packed(&mut writer)?;
        self.inviter.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
