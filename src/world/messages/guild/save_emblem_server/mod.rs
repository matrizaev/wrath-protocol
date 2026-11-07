use super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client `MSG_SAVE_GUILD_EMBLEM` body (`0x01F1`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSaveGuildEmblem {
    result: u32,
}

impl SmsgSaveGuildEmblem {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01F1;

    /// Creates a result retaining every raw u32 value.
    pub const fn new(result: u32) -> Self {
        Self { result }
    }

    /// Raw result word; no selector narrows its value or body size.
    #[must_use]
    pub const fn result(&self) -> u32 {
        self.result
    }

    /// Decodes exactly one result word.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let result = reader.read_u32_le()?;
        Ok(Self::new(result))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(4)
    }

    /// Encodes the raw result word without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.result)?;
        Ok(writer.finish())
    }
}
