//! Wire message: `CMSG_TIME_SYNC_RESP` (C→S, opcode 0x0391).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Independent counter and client millisecond timestamp, exactly 8 body bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTimeSyncResponse {
    counter: u32,
    client_timestamp: u32,
}

impl CmsgTimeSyncResponse {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0391;
    /// Constructs raw words without counter matching or clock arithmetic.
    ///
    /// # Errors
    ///
    /// Currently infallible: every pair of u32 words is representable.
    pub const fn try_new(counter: u32, client_timestamp: u32) -> Result<Self, LivenessError> {
        Ok(Self {
            counter,
            client_timestamp,
        })
    }
    /// Returns the counter word.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Returns the raw client timestamp in milliseconds.
    #[must_use]
    pub const fn client_timestamp(&self) -> u32 {
        self.client_timestamp
    }
    /// Decodes exactly two little-endian words, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self {
            counter: reader.read_u32_le()?,
            client_timestamp: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }
    /// Returns the exact body size (8).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LivenessError> {
        Ok(8)
    }
    /// Encodes both words into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u32_le(self.counter)?;
        writer.write_u32_le(self.client_timestamp)?;
        Ok(writer.finish())
    }
}
