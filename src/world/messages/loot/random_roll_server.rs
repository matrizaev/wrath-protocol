//! Wire message: server direction of `MSG_RANDOM_ROLL` (opcode `0x01FB`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server result containing bounds, result, and full roller GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgRandomRollServer {
    /// Raw minimum word.
    pub minimum: u32,
    /// Raw maximum word.
    pub maximum: u32,
    /// Raw actual-roll word.
    pub actual_roll: u32,
    /// Roller GUID in full eight-byte form.
    pub roller: Guid,
}

impl MsgRandomRollServer {
    /// Bidirectional opcode.
    pub const OPCODE: u16 = 0x01FB;

    /// Decodes one complete 20-byte server body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        Ok(Self {
            minimum: reader.read_u32_le()?,
            maximum: reader.read_u32_le()?,
            actual_roll: reader.read_u32_le()?,
            roller: Guid::read_full(reader)?,
        })
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        20
    }

    /// Encodes the result and full GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.minimum)?;
        writer.write_u32_le(self.maximum)?;
        writer.write_u32_le(self.actual_roll)?;
        writer.write_u64_le(self.roller.value())?;
        Ok(writer.finish())
    }
}
