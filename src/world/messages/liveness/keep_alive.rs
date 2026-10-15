//! Wire message: `CMSG_KEEP_ALIVE` (C→S, opcode 0x0407).

use super::LivenessError;
use crate::codec::reader::Reader;

/// Empty keep-alive body, established by native build-12340 writer 0x408520.
///
/// Timeout handling and connection state remain caller-owned.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgKeepAlive;

impl CmsgKeepAlive {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0407;
    /// Constructs the empty message.
    pub const fn new() -> Self {
        Self
    }
    /// Decodes an exactly empty body without modifying input.
    ///
    /// # Errors
    ///
    /// Returns a read error if any trailing bytes exist.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }
    /// Returns the exact body size (0).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LivenessError> {
        Ok(0)
    }
    /// Returns empty owned output; no allocation or external state changes.
    ///
    /// # Errors
    ///
    /// This empty-body operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        Ok(Vec::new())
    }
}
