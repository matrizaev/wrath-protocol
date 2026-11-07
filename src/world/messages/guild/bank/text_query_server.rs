//! Wire message: `MSG_QUERY_GUILD_BANK_TEXT`, S→C, opcode `0x040A`.

use super::super::GuildError;
use super::super::wire::{add_length, read_native_bounded_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const TEXT_MAXIMUM_CONTENT_LENGTH: usize = 0x1FFF;

/// Server `0x040A`: returns guild-bank tab text.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildBankTextQuery {
    tab: u8,
    text: WireCString,
}

impl SmsgGuildBankTextQuery {
    /// World opcode.
    pub const OPCODE: u16 = 0x040A;

    /// Native text `GetString` destination-buffer capacity, including NUL.
    pub const TEXT_BUFFER_CAPACITY: usize = 0x2000;

    /// Creates a text response from raw NUL-free bytes after validating the
    /// native client `GetString` capacity, including its terminating NUL.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when text exceeds 8,191 content
    /// bytes, [`GuildError::Primitive`] for invalid `CString` storage, or
    /// [`GuildError::LengthOverflow`] for checked size overflow.
    pub fn try_new(tab: u8, text: WireCString) -> Result<Self, GuildError> {
        string_len(
            "guild-bank tab text",
            &text,
            Some(TEXT_MAXIMUM_CONTENT_LENGTH),
        )?;
        Ok(Self { tab, text })
    }

    /// Raw tab index.
    #[must_use]
    pub const fn tab(&self) -> u8 {
        self.tab
    }

    /// Raw text bytes.
    #[must_use]
    pub const fn text(&self) -> &WireCString {
        &self.text
    }

    /// Returns checked body length, including `CString` terminator. Text is
    /// limited to 8,191 content bytes, matching native client `GetString`
    /// capacity including NUL.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when text exceeds the native client
    /// capacity, [`GuildError::Primitive`] for invalid `CString` storage, or
    /// [`GuildError::LengthOverflow`] for checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        add_length(
            1,
            string_len(
                "guild-bank tab text",
                &self.text,
                Some(TEXT_MAXIMUM_CONTENT_LENGTH),
            )?,
            "guild-bank tab text",
        )
    }

    /// Encodes tab and raw-byte `CString` after validating native client
    /// `GetString` capacity.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for over-capacity text,
    /// [`GuildError::Primitive`], [`GuildError::LengthOverflow`], or
    /// [`GuildError::Write`].
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.tab)?;
        write_string(
            &mut writer,
            "guild-bank tab text",
            &self.text,
            Some(TEXT_MAXIMUM_CONTENT_LENGTH),
        )?;
        Ok(writer.finish())
    }

    /// Decodes a complete response using native bounded `GetString` behavior.
    ///
    /// Capacity includes the NUL byte, so decoded content is at most capacity
    /// minus one bytes. A missing NUL within capacity is rejected before any
    /// later bytes are parsed; native instead advances its cursor past the
    /// datastore in that case. Complete-body decode rejects trailing bytes.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation, missing bounded terminator,
    /// or trailing bytes; allocation failures remain typed.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let tab = reader.read_u8()?;
        let text = read_native_bounded_string(reader, Self::TEXT_BUFFER_CAPACITY)?;
        Self::try_new(tab, text)
    }
}
