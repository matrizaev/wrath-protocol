//! Wire message: `SMSG_TIME_SYNC_REQ` (S→C, opcode 0x0390).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Time-sync counter, exactly one little-endian u32 (4 body bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTimeSyncRequest {
    counter: u32,
}

impl SmsgTimeSyncRequest {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0390;
    /// Constructs a request; zero and rollover values are independent messages.
    ///
    /// # Errors
    ///
    /// Currently infallible: all counter words are representable.
    pub const fn try_new(counter: u32) -> Result<Self, LivenessError> {
        Ok(Self { counter })
    }
    /// Returns the raw counter word.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Decodes exactly one counter word, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self {
            counter: reader.read_u32_le()?,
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
