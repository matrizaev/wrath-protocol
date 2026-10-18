//! Wire message: `SMSG_PONG` (S→C, opcode 0x01DD).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// `SmsgPong` sequence, exactly one little-endian u32 (4 body bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPong {
    sequence: u32,
}

impl SmsgPong {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01DD;
    /// Constructs a pong without checking outstanding ping state.
    ///
    /// # Errors
    ///
    /// Currently infallible: all sequence words are representable.
    pub const fn try_new(sequence: u32) -> Result<Self, LivenessError> {
        Ok(Self { sequence })
    }
    /// Returns the raw sequence word.
    #[must_use]
    pub const fn sequence(&self) -> u32 {
        self.sequence
    }
    /// Decodes exactly one sequence word, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self {
            sequence: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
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
