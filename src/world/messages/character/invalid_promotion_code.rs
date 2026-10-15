//! Wire message: `SMSG_INVALID_PROMOTION_CODE` (S→C, opcode 0x01E7).

use super::{CharacterError, decode_with, encode_with};

/// Reviewed empty server notification, opcode `0x01E7` (S→C).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInvalidPromotionCode;
impl SmsgInvalidPromotionCode {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01E7;
    /// Constructs the empty notification.
    pub const fn new() -> Self {
        Self
    }
    /// Decodes the reviewed empty body; native trailing-byte behavior is unknown.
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
