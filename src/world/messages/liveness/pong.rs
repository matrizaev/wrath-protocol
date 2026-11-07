//! Wire message: `SMSG_PONG` (S→C, opcode 0x01DD).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// `SmsgPong` sequence, exactly one little-endian u32 (4 body bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPong {
    /// Raw ping sequence word.
    pub sequence: u32,
}

impl SmsgPong {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01DD;
    /// Decodes exactly one sequence word, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LivenessError> {
        Ok(Self {
            sequence: reader.read_u32_le()?,
        })
    }

    /// Returns the exact body size (4).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LivenessError> {
        Ok(4)
    }
    /// Encodes the sequence into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.sequence)?;
        Ok(writer.finish())
    }
}
