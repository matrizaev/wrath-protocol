//! Wire message: client direction of `MSG_RANDOM_ROLL` (opcode `0x01FB`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request carrying raw minimum and maximum roll words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgRandomRollClient {
    /// Raw minimum word; gameplay ordering is not codec validation.
    pub minimum: u32,
    /// Raw maximum word; server policy is not codec validation.
    pub maximum: u32,
}

impl MsgRandomRollClient {
    /// Bidirectional opcode.
    pub const OPCODE: u32 = 0x01FB;

    /// Decodes one complete eight-byte client body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self {
            minimum: reader.read_u32_le()?,
            maximum: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes the two raw words.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.minimum)?;
        writer.write_u32_le(self.maximum)?;
        Ok(writer.finish())
    }
}
