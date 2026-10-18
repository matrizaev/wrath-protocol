//! `CMSG_CANCEL_AUTO_REPEAT_SPELL` (C→S, opcode `0x026D`); empty body.

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty client request to cancel auto-repeat spell.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCancelAutoRepeatSpell;

impl CmsgCancelAutoRepeatSpell {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x026D;

    /// Constructs empty request.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes exactly empty body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns zero body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(0)
    }

    /// Encodes empty body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
