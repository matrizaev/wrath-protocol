//! `CMSG_CALENDAR_COMPLAIN` (C→S, opcode `0x0446`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Calendar complaint containing three full u64 identifiers in native order.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarComplain {
    /// Responsible player GUID.
    pub responsible_player: Guid,
    /// Raw calendar event identifier.
    pub event_id: u64,
    /// Raw calendar invite identifier.
    pub invite_id: u64,
}

impl CmsgCalendarComplain {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0446;

    /// Decodes three full little-endian u64 values.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            responsible_player: Guid::read_full(&mut reader)?,
            event_id: reader.read_u64_le()?,
            invite_id: reader.read_u64_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns fixed body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        24
    }

    /// Encodes all three full-width identifiers.
    ///
    /// # Errors
    /// Returns allocation or writer failure without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.responsible_player.value())?;
        writer.write_u64_le(self.event_id)?;
        writer.write_u64_le(self.invite_id)?;
        Ok(writer.finish())
    }
}
