//! Wire message: `MSG_MOVE_WORLDPORT_ACK` (C→S, opcode `0x00DC`).

use super::TeleportError;
use crate::codec::reader::Reader;

/// `MSG_MOVE_WORLDPORT_ACK` (00DC, C→S): empty body, not a zeroed teleport.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMoveWorldportAck;
impl CmsgMoveWorldportAck {
    /// Client opcode. No native server direction is admitted.
    pub const OPCODE: u32 = 0x00DC;
    /// Constructs the zero-field acknowledgment.
    pub const fn new() -> Self {
        Self
    }
    /// Accepts exactly zero body bytes; input is unchanged on failure.
    /// # Errors
    /// Returns typed trailing-byte failure for any nonempty body.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }
    /// Exact body size, excluding opcode/header.
    /// # Errors
    /// None; the body is empty.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(0)
    }
    /// Produces an empty owned buffer, without allocation or caller mutation.
    /// # Errors
    /// None; an empty buffer requires no allocation.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        Ok(Vec::new())
    }
}
