//! Wire message: `SMSG_CORPSE_RECLAIM_DELAY` (S→C, opcode `0x0269`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Corpse-reclaim delay (`SMSG_CORPSE_RECLAIM_DELAY`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCorpseReclaimDelay {
    delay_milliseconds: u32,
}

impl SmsgCorpseReclaimDelay {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0269;

    /// Constructs a delay retaining raw milliseconds.
    pub const fn new(delay_milliseconds: u32) -> Self {
        Self { delay_milliseconds }
    }

    /// Delay in raw milliseconds, as read by build-12340 client.
    #[must_use]
    pub const fn delay_milliseconds(&self) -> u32 {
        self.delay_milliseconds
    }

    /// Decodes one complete four-byte millisecond word.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, DeathError> {
        Ok(4)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.delay_milliseconds)?;
        Ok(writer.finish())
    }
}
