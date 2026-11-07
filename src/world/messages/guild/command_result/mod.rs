use super::wire::{read_string, string_len, write_string};
use super::{GuildCommandResult, GuildError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Server guild command result (`0x0093`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildCommandResult {
    result: GuildCommandResult,
}

impl SmsgGuildCommandResult {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0093;

    /// Constructs a result while preserving raw command/result selectors.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] if name exceeds native 96-byte buffer.
    pub fn try_new(command: u32, name: WireCString, result: u32) -> Result<Self, GuildError> {
        Ok(Self {
            result: GuildCommandResult::try_new(command, name, result)?,
        })
    }

    /// Raw command selector, bounded name, and raw result selector.
    #[must_use]
    pub const fn result(&self) -> &GuildCommandResult {
        &self.result
    }

    /// Decodes command `u32`, bounded `CString`, and result `u32`.
    ///
    /// # Errors
    /// Returns typed truncation, bounded-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let command = reader.read_u32_le()?;
        let name = read_string(reader, Some(95))?;
        let result = reader.read_u32_le()?;
        Self::try_new(command, name, result)
    }

    /// Exact variable body length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] if name exceeds its native buffer or
    /// [`GuildError::LengthOverflow`] if combined length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        super::wire::add_length(
            8,
            string_len("command-result name", self.result.name(), Some(95))?,
            "SMSG_GUILD_COMMAND_RESULT body",
        )
    }

    /// Encodes command, name, and result without a frame header.
    ///
    /// # Errors
    /// Returns output allocation or native-bound errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.result.command())?;
        write_string(
            &mut writer,
            "command-result name",
            self.result.name(),
            Some(95),
        )?;
        writer.write_u32_le(self.result.result())?;
        Ok(writer.finish())
    }
}
