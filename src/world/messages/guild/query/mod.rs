use super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client guild-info cache query (`0x0054`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildQuery {
    guild_id: u32,
}

impl CmsgGuildQuery {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0054;

    /// Creates a query retaining the full guild ID word.
    pub const fn new(guild_id: u32) -> Self {
        Self { guild_id }
    }

    /// Raw guild ID word.
    #[must_use]
    pub const fn guild_id(&self) -> u32 {
        self.guild_id
    }

    /// Decodes exactly one guild ID word.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let guild_id = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self::new(guild_id))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(4)
    }

    /// Encodes the guild ID as little-endian u32 without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.guild_id)?;
        Ok(writer.finish())
    }
}
