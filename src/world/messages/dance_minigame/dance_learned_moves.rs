//! `SMSG_LEARNED_DANCE_MOVES` (S→C, opcode `0x0455`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw 64-bit learned-dance-moves mask.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLearnedDanceMoves {
    /// Preserved full mask word.
    pub learned_moves: u64,
}

impl SmsgLearnedDanceMoves {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0455;
    /// Decodes one raw 64-bit mask.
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
            learned_moves: reader.read_u64_le()?,
        })
    }
    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }
    /// Encodes one raw mask word.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.learned_moves)?;
        Ok(writer.finish())
    }
}
