//! `SMSG_INVALIDATE_DANCE` (S→C, opcode `0x0453`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Cache invalidation for one raw dance ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInvalidateDance {
    /// Raw dance ID.
    pub dance_id: u32,
}

impl SmsgInvalidateDance {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0453;
    /// Decodes one raw ID.
    ///
    /// # Errors
    /// Returns a typed error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DanceMinigameError> {
        Ok(Self {
            dance_id: reader.read_u32_le()?,
        })
    }
    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }
    /// Encodes one raw ID.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.dance_id)?;
        Ok(writer.finish())
    }
}
