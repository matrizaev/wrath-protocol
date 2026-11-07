//! `SMSG_CALENDAR_EVENT_STATUS` (S→C, opcode `0x043C`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, Guid, PackedCalendarTime};

/// Event-status update preserving all raw status and flag bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventStatus {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw event flags.
    pub flags: u32,
    /// Raw invitation-status byte.
    pub status: u8,
    /// Raw marker/rank byte.
    pub rank_marker: u8,
    /// Raw response-time word.
    pub response_time: u32,
}

impl SmsgCalendarEventStatus {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x043C;

    /// Decodes the exact native field sequence.
    ///
    /// # Errors
    /// Returns reader, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        Ok(Self {
            invitee: Guid::read_packed(reader)?,
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            flags: reader.read_u32_le()?,
            status: reader.read_u8()?,
            rank_marker: reader.read_u8()?,
            response_time: reader.read_u32_le()?,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns packed-length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        self.invitee
            .encoded_packed_len()
            .checked_add(22)
            .ok_or(CalendarError::LengthOverflow {
                field: "event-status response body",
            })
    }

    /// Encodes the native status update.
    ///
    /// # Errors
    /// Returns primitive, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.invitee.write_packed(&mut writer)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.flags)?;
        writer.write_u8(self.status)?;
        writer.write_u8(self.rank_marker)?;
        writer.write_u32_le(self.response_time)?;
        Ok(writer.finish())
    }
}
