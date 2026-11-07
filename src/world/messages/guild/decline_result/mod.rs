use super::GuildError;
use super::wire::{read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Server guild-invitation decline notice (`0x0086`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildDecline {
    player_name: WireCString,
}

impl SmsgGuildDecline {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0086;

    /// Creates a decline notice after the native 48-byte buffer check.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when name exceeds 47 content bytes.
    pub fn try_new(player_name: WireCString) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("declined player name", &player_name, 47)?;
        Ok(Self { player_name })
    }

    /// Player-name bytes excluding the wire terminator.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Decodes one `CString` bounded by native 48-byte buffer.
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
        let player_name = read_string(reader, Some(47))?;
        Self::try_new(player_name)
    }

    /// Exact encoded `CString` length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] if the name exceeds the native buffer.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        string_len("declined player name", &self.player_name, Some(47))
    }

    /// Encodes the player name without a frame header.
    ///
    /// # Errors
    /// Returns output allocation or native-bound errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(
            &mut writer,
            "declined player name",
            &self.player_name,
            Some(47),
        )?;
        Ok(writer.finish())
    }
}
