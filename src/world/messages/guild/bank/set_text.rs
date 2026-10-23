//! Wire message: `CMSG_SET_GUILD_BANK_TEXT`, C→S, opcode `0x040B`.

use super::super::GuildError;
use super::super::wire::{add_length, read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client `0x040B`: set guild-bank tab text.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetGuildBankText {
    tab: u8,
    text: WireCString,
}

impl CmsgSetGuildBankText {
    /// World opcode.
    pub const OPCODE: u32 = 0x040B;

    /// Creates a tab-text request from raw NUL-free bytes.
    pub const fn new(tab: u8, text: WireCString) -> Self {
        Self { tab, text }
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

    /// Returns checked body length, including `CString` terminator.
    ///
    /// # Errors
    /// Returns [`GuildError::Primitive`] for invalid `CString` storage or
    /// [`GuildError::LengthOverflow`] for checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        add_length(
            1,
            string_len("guild-bank tab text", &self.text, None)?,
            "guild-bank tab text",
        )
    }

    /// Encodes tab and raw-byte `CString`.
    ///
    /// # Errors
    /// Returns [`GuildError::Primitive`], [`GuildError::LengthOverflow`], or
    /// [`GuildError::Write`].
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.tab)?;
        write_string(&mut writer, "guild-bank tab text", &self.text, None)?;
        Ok(writer.finish())
    }

    /// Decodes a complete tab-text request and retains raw text bytes.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation, missing terminator, or
    /// trailing bytes; allocation failures remain typed.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let tab = reader.read_u8()?;
        let text = read_string(&mut reader, None)?;
        reader.finish()?;
        Ok(Self::new(tab, text))
    }
}
