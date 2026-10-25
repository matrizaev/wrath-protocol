//! `CMSG_CALENDAR_REMOVE_EVENT` (C→S, opcode `0x042F`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId};

/// Event-removal request with native one-byte derived marker.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarRemoveEvent {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Moderator/owner invitation identifier.
    pub moderator_invite_id: CalendarInviteId,
    /// Raw one-byte marker; native writer derives this from event flags.
    pub guild_event_marker: u8,
}

impl CmsgCalendarRemoveEvent {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x042F;

    /// Decodes two full u64 IDs and the native u8 marker.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            moderator_invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            guild_event_marker: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(17)
    }

    /// Encodes two full IDs and the raw marker byte.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(17)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.moderator_invite_id.value())?;
        writer.write_u8(self.guild_event_marker)?;
        Ok(writer.finish())
    }
}
