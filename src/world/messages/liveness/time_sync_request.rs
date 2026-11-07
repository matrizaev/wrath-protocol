//! Wire message: `SMSG_TIME_SYNC_REQ` (S→C, opcode 0x0390).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Time-sync counter, exactly one little-endian u32 (4 body bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTimeSyncRequest {
    /// Raw time-sync counter word.
    pub counter: u32,
}

impl SmsgTimeSyncRequest {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0390;
    /// Decodes exactly one counter word, leaving input unchanged.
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
            counter: reader.read_u32_le()?,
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
    /// Encodes the counter into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.counter)?;
        Ok(writer.finish())
    }
}
