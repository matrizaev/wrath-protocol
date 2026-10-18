//! Wire message: `CMSG_PING` (C→S, opcode 0x01DC).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// `CmsgPing` sequence and independently reported latency, exactly 8 body bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPing {
    sequence: u32,
    latency_ms: u32,
}

impl CmsgPing {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01DC;

    /// Constructs independent full-width sequence and latency words.
    ///
    /// # Errors
    ///
    /// Currently infallible: every pair of u32 words is representable.
    pub const fn try_new(sequence: u32, latency_ms: u32) -> Result<Self, LivenessError> {
        Ok(Self {
            sequence,
            latency_ms,
        })
    }

    /// Returns the sequence word without matching it against session state.
    #[must_use]
    pub const fn sequence(&self) -> u32 {
        self.sequence
    }

    /// Returns the reported latency in milliseconds.
    #[must_use]
    pub const fn latency_ms(&self) -> u32 {
        self.latency_ms
    }

    /// Decodes exactly two little-endian words.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes; input is unchanged.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self {
            sequence: reader.read_u32_le()?,
            latency_ms: reader.read_u32_le()?,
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
        writer.write_u32_le(self.sequence)?;
        writer.write_u32_le(self.latency_ms)?;
        Ok(writer.finish())
    }
}
