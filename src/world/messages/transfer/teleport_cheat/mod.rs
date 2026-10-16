//! Wire message: `MSG_MOVE_TELEPORT_CHEAT` (C→S, opcode `0x00C6`).

use super::TeleportError;
use crate::codec::writer::Writer;
use crate::types::Vector4;

/// `MSG_MOVE_TELEPORT_CHEAT` (00C6, C→S): four XYZO float words,16 bytes.
/// Native `port` computes this opcode; pinned reference incorrectly claims S→C.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveTeleportCheatClient {
    position: Vector4,
}
impl MsgMoveTeleportCheatClient {
    /// Client opcode, not a guessed server echo.
    pub const OPCODE: u32 = 0x00C6;
    /// Constructs lossless coordinate metadata; no permissions/coordinate checks.
    pub const fn new(position: Vector4) -> Self {
        Self { position }
    }
    /// Raw XYZO words.
    pub const fn position(&self) -> Vector4 {
        self.position
    }
    /// Decodes exactly one body, without caller input/state mutation.
    /// # Errors
    /// Returns vector boundary errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        Ok(Self::new(Vector4::decode_le(input)?))
    }
    /// Exact body size excluding opcode/header.
    /// # Errors
    /// None; fixed16-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(16)
    }
    /// Encodes fresh owned output; no partial bytes escape on failure.
    /// # Errors
    /// Returns output allocation/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(16)?;
        w.write_bytes(&self.position.encode_le())?;
        Ok(w.finish())
    }
}
