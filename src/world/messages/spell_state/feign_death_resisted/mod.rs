//! `SMSG_FEIGN_DEATH_RESISTED` (S→C, opcode `0x02B4`); empty body.

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty server notification that feign death was resisted.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgFeignDeathResisted;

impl SmsgFeignDeathResisted {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02B4;

    /// Constructs empty notification.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes exactly empty body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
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
