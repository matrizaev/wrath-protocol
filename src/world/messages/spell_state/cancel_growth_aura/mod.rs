//! `CMSG_CANCEL_GROWTH_AURA` (C→S, opcode `0x029B`); empty body.

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty client request to cancel growth aura.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCancelGrowthAura;

impl CmsgCancelGrowthAura {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x029B;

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
