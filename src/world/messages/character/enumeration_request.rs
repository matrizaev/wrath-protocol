//! Wire message: `CMSG_CHAR_ENUM` (C→S, opcode 0x0037).

use super::{CharacterError, decode_with, encode_with};

/// Empty client request to enumerate characters, opcode `0x0037` (C→S).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCharEnum;
impl CmsgCharEnum {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0037;
    /// Constructs the empty request.
    pub const fn new() -> Self {
        Self
    }
    /// Decodes the reviewed empty body, rejecting any trailing bytes.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |_| Ok(Self))
    }
    /// Returns the exact empty-body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }
    /// Encodes the empty body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(0, |_| Ok(()))
    }
}
