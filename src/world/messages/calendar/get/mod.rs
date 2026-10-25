//! `CMSG_CALENDAR_GET_CALENDAR` (C→S, opcode `0x0429`).

use super::CalendarError;
use crate::codec::reader::Reader;

/// Empty calendar-query request body.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarGetCalendar;

impl CmsgCalendarGetCalendar {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0429;

    /// Decodes exactly one empty request body.
    ///
    /// # Errors
    /// Returns a trailing-byte failure if `input` is nonempty.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact body length, always zero.
    ///
    /// # Errors
    /// The constant body length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(0)
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// This empty body requires no allocation and cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        Ok(Vec::new())
    }
}
