use super::wire::{read_string, string_len, write_string};
use super::{GuildError, GuildInfoRecord};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{PackedCalendarTime, WireCString};

/// Server guild information notice (`0x0088`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildInfo {
    guild_name: WireCString,
    info: GuildInfoRecord,
}

impl SmsgGuildInfo {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0088;

    /// Creates guild information after native 96-byte name-buffer validation.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when the guild name exceeds 95 bytes.
    pub fn try_new(
        guild_name: WireCString,
        created: PackedCalendarTime,
        members: u32,
        accounts: u32,
    ) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("guild info name", &guild_name, 95)?;
        Ok(Self {
            guild_name,
            info: GuildInfoRecord {
                created,
                members,
                accounts,
            },
        })
    }

    /// Guild-name bytes excluding the wire terminator.
    #[must_use]
    pub const fn guild_name(&self) -> &WireCString {
        &self.guild_name
    }

    /// Raw packed date and counts.
    pub const fn info(&self) -> GuildInfoRecord {
        self.info
    }

    /// Decodes bounded guild name, packed calendar u32, and two count words.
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
        let guild_name = read_string(reader, Some(95))?;
        let created = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let members = reader.read_u32_le()?;
        let accounts = reader.read_u32_le()?;
        Self::try_new(guild_name, created, members, accounts)
    }

    /// Exact body length including the bounded guild-name `CString`.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] if name exceeds its native buffer or
    /// [`GuildError::LengthOverflow`] if combined length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        super::wire::add_length(
            string_len("guild info name", &self.guild_name, Some(95))?,
            12,
            "SMSG_GUILD_INFO body",
        )
    }

    /// Encodes the name, calendar word, and count words without a frame header.
    ///
    /// # Errors
    /// Returns output allocation or native-bound errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(&mut writer, "guild info name", &self.guild_name, Some(95))?;
        writer.write_u32_le(self.info.created.bits())?;
        writer.write_u32_le(self.info.members)?;
        writer.write_u32_le(self.info.accounts)?;
        Ok(writer.finish())
    }
}
