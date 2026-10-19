//! Wire message: `CMSG_OPT_OUT_OF_LOOT` (C→S, opcode `0x0409`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Group-loot pass preference as its complete raw u32 wire value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgOptOutOfLoot {
    /// Raw word; `AzerothCore` reads u32 and native sender writes its u32 value.
    pub pass_on_loot: u32,
}

impl CmsgOptOutOfLoot {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0409;

    /// Decodes one complete four-byte body without bool normalization.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self {
            pass_on_loot: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw u32 value.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.pass_on_loot)?;
        Ok(writer.finish())
    }
}
