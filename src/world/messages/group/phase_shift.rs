//! Phase-shift server notification body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server phase-shift update (`SMSG_SET_PHASE_SHIFT`, S→C, opcode `0x047C`).
/// The phase word remains raw; its bit meaning is outside codec validation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetPhaseShift {
    /// Raw phase word.
    pub new_phase: u32,
}

impl SmsgSetPhaseShift {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x047C;

    /// Decodes exactly one raw little-endian phase word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        Ok(Self {
            new_phase: reader.read_u32_le()?,
        })
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the raw little-endian phase word.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.new_phase)?;
        Ok(writer.finish())
    }
}
