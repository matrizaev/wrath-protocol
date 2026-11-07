use super::wire::{read_string, string_len, write_string};
use super::{GUILD_MAX_RANKS, GuildError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Server guild-template query response (`0x0055`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildQueryResponse {
    guild_id: u32,
    guild_name: WireCString,
    rank_names: [WireCString; GUILD_MAX_RANKS],
    emblem_style: u32,
    emblem_color: u32,
    border_style: u32,
    border_color: u32,
    background_color: u32,
    rank_count: u32,
}

impl SmsgGuildQueryResponse {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0055;

    /// Constructs a response after native name and rank-name buffer checks.
    ///
    /// The rank-count word is retained independently from the ten transmitted
    /// rank names. Native `GuildStats_C::Unpack` reads that trailing u32.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when name widths exceed native buffers.
    #[expect(
        clippy::too_many_arguments,
        reason = "constructor mirrors native query-response fields without inventing another aggregate type"
    )]
    pub fn try_new(
        guild_id: u32,
        guild_name: WireCString,
        rank_names: [WireCString; GUILD_MAX_RANKS],
        emblem_style: u32,
        emblem_color: u32,
        border_style: u32,
        border_color: u32,
        background_color: u32,
        rank_count: u32,
    ) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("guild query name", &guild_name, 95)?;
        for rank_name in &rank_names {
            super::types::ensure_string_limit("guild query rank name", rank_name, 63)?;
        }
        Ok(Self {
            guild_id,
            guild_name,
            rank_names,
            emblem_style,
            emblem_color,
            border_style,
            border_color,
            background_color,
            rank_count,
        })
    }

    /// Raw guild identifier.
    #[must_use]
    pub const fn guild_id(&self) -> u32 {
        self.guild_id
    }

    /// Guild-name bytes excluding the wire terminator.
    #[must_use]
    pub const fn guild_name(&self) -> &WireCString {
        &self.guild_name
    }

    /// Exactly ten ordered rank-name `CStrings`.
    #[must_use]
    pub const fn rank_names(&self) -> &[WireCString; GUILD_MAX_RANKS] {
        &self.rank_names
    }

    /// Raw emblem style word.
    #[must_use]
    pub const fn emblem_style(&self) -> u32 {
        self.emblem_style
    }

    /// Raw emblem color word.
    #[must_use]
    pub const fn emblem_color(&self) -> u32 {
        self.emblem_color
    }

    /// Raw border style word.
    #[must_use]
    pub const fn border_style(&self) -> u32 {
        self.border_style
    }

    /// Raw border color word.
    #[must_use]
    pub const fn border_color(&self) -> u32 {
        self.border_color
    }

    /// Raw background color word.
    #[must_use]
    pub const fn background_color(&self) -> u32 {
        self.background_color
    }

    /// Raw rank-count word following all five emblem words.
    #[must_use]
    pub const fn rank_count(&self) -> u32 {
        self.rank_count
    }

    /// Decodes name, ten bounded rank names, five emblem words, and rank count.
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
        let guild_id = reader.read_u32_le()?;
        let guild_name = read_string(reader, Some(95))?;
        let rank_names = [
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
            read_string(reader, Some(63))?,
        ];
        let emblem_style = reader.read_u32_le()?;
        let emblem_color = reader.read_u32_le()?;
        let border_style = reader.read_u32_le()?;
        let border_color = reader.read_u32_le()?;
        let background_color = reader.read_u32_le()?;
        let rank_count = reader.read_u32_le()?;
        Self::try_new(
            guild_id,
            guild_name,
            rank_names,
            emblem_style,
            emblem_color,
            border_style,
            border_color,
            background_color,
            rank_count,
        )
    }

    /// Exact variable body length including ten bounded `CStrings` and six `u32`s.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for native-buffer overflow or
    /// [`GuildError::LengthOverflow`] if combined length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        let mut length = 28_usize;
        length = super::wire::add_length(
            length,
            string_len("guild query name", &self.guild_name, Some(95))?,
            "SMSG_GUILD_QUERY_RESPONSE body",
        )?;
        for rank_name in &self.rank_names {
            length = super::wire::add_length(
                length,
                string_len("guild query rank name", rank_name, Some(63))?,
                "SMSG_GUILD_QUERY_RESPONSE body",
            )?;
        }
        Ok(length)
    }

    /// Encodes the complete guild query response without a frame header.
    ///
    /// # Errors
    /// Returns output allocation or native-bound errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.guild_id)?;
        write_string(&mut writer, "guild query name", &self.guild_name, Some(95))?;
        for rank_name in &self.rank_names {
            write_string(&mut writer, "guild query rank name", rank_name, Some(63))?;
        }
        writer.write_u32_le(self.emblem_style)?;
        writer.write_u32_le(self.emblem_color)?;
        writer.write_u32_le(self.border_style)?;
        writer.write_u32_le(self.border_color)?;
        writer.write_u32_le(self.background_color)?;
        writer.write_u32_le(self.rank_count)?;
        Ok(writer.finish())
    }
}
