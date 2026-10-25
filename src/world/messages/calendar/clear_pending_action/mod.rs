//! `SMSG_CALENDAR_CLEAR_PENDING_ACTION` (S→C, opcode `0x04BB`).

use super::CalendarError;
use crate::codec::reader::Reader;

/// Empty notification that clears client pending-action state.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarClearPendingAction;

impl SmsgCalendarClearPendingAction {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04BB;

    /// Decodes exactly one empty notification body.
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
