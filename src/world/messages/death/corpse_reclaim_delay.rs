//! Wire message: `SMSG_CORPSE_RECLAIM_DELAY` (S→C, opcode `0x0269`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Corpse-reclaim delay (`SMSG_CORPSE_RECLAIM_DELAY`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCorpseReclaimDelay {
    /// Raw reclaim delay in milliseconds.
    pub delay_milliseconds: u32,
}

impl SmsgCorpseReclaimDelay {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0269;

    /// Decodes one complete four-byte millisecond word.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DeathError> {
        Ok(Self {
            delay_milliseconds: reader.read_u32_le()?,
        })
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
