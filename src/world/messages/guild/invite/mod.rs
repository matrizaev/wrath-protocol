use super::GuildError;
use super::wire::{read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Server guild invitation notice (`0x0083`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildInvite {
    inviter_name: WireCString,
    guild_name: WireCString,
}

impl SmsgGuildInvite {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0083;

    /// Constructs an invitation after native 48- and 96-byte buffer checks.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when inviter exceeds 47 or guild name
    /// exceeds 95 content bytes.
    pub fn try_new(inviter_name: WireCString, guild_name: WireCString) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("inviter name", &inviter_name, 47)?;
        super::types::ensure_string_limit("invited guild name", &guild_name, 95)?;
        Ok(Self {
            inviter_name,
            guild_name,
        })
    }

    /// Inviter-name bytes excluding the wire terminator.
    #[must_use]
    pub const fn inviter_name(&self) -> &WireCString {
        &self.inviter_name
    }

    /// Guild-name bytes excluding the wire terminator.
    #[must_use]
    pub const fn guild_name(&self) -> &WireCString {
        &self.guild_name
    }

    /// Decodes two native bounded `CStrings` in inviter/guild order.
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
        let inviter_name = read_string(reader, Some(47))?;
        let guild_name = read_string(reader, Some(95))?;
        Self::try_new(inviter_name, guild_name)
    }

    /// Exact encoded body length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for an overlong name or
    /// [`GuildError::LengthOverflow`] if combined length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        let inviter = string_len("inviter name", &self.inviter_name, Some(47))?;
        let guild = string_len("invited guild name", &self.guild_name, Some(95))?;
        super::wire::add_length(inviter, guild, "guild invite body")
    }

    /// Encodes inviter and guild names without a frame header.
    ///
    /// # Errors
    /// Returns output allocation or native-bound errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(&mut writer, "inviter name", &self.inviter_name, Some(47))?;
        write_string(
            &mut writer,
            "invited guild name",
            &self.guild_name,
            Some(95),
        )?;
        Ok(writer.finish())
    }
}
