//! `CMSG_CALENDAR_GUILD_FILTER` (C→S, opcode `0x042B`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw minimum/maximum level and minimum-rank selectors for guild filtering.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarGuildFilter {
    /// Raw minimum-level selector.
    pub minimum_level: u32,
    /// Raw maximum-level selector.
    pub maximum_level: u32,
    /// Raw minimum-rank selector.
    pub minimum_rank: u32,
}

impl CmsgCalendarGuildFilter {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x042B;

    /// Decodes the three ordered little-endian u32 values.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            minimum_level: reader.read_u32_le()?,
            maximum_level: reader.read_u32_le()?,
            minimum_rank: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(12)
    }

    /// Encodes the three raw selectors.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u32_le(self.minimum_level)?;
        writer.write_u32_le(self.maximum_level)?;
        writer.write_u32_le(self.minimum_rank)?;
        Ok(writer.finish())
    }
}
