//! Wire message: `CMSG_WORLD_STATE_UI_TIMER_UPDATE` (C→S, opcode 0x04F6).

use super::QueryError;
use crate::codec::reader::Reader;

/// Request for UI time; exactly zero body bytes.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgWorldStateUiTimerUpdate;

impl CmsgWorldStateUiTimerUpdate {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04F6;
    /// Constructs an empty request.
    pub const fn new() -> Self {
        Self
    }
    /// Decodes an exactly empty body without modifying input.
    ///
    /// # Errors
    ///
    /// Returns a read error if body contains any bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }
    /// Returns exact body length (0).
    ///
    /// # Errors
    ///
    /// Cannot fail for an empty body.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(0)
    }
    /// Returns empty owned output without allocation or state changes.
    ///
    /// # Errors
    ///
    /// Cannot fail for an empty body.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        Ok(Vec::new())
    }
}
