//! Wire message: `CMSG_GUILD_BANK_UPDATE_TAB`, C→S, opcode `0x03EB`.

use super::super::GuildError;
use super::super::wire::{
    add_length, read_guid, read_string, string_len, write_guid, write_string,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client `0x03EB`: replace guild-bank tab name and icon strings.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankUpdateTab {
    banker: Guid,
    tab: u8,
    name: WireCString,
    icon: WireCString,
}

impl CmsgGuildBankUpdateTab {
    /// World opcode.
    pub const OPCODE: u32 = 0x03EB;

    /// Creates a tab update from raw NUL-free strings without applying text policy.
    pub const fn new(banker: Guid, tab: u8, name: WireCString, icon: WireCString) -> Self {
        Self {
            banker,
            tab,
            name,
            icon,
        }
    }

    /// Banker GUID.
    pub const fn banker(&self) -> Guid {
        self.banker
    }

    /// Raw tab index.
    #[must_use]
    pub const fn tab(&self) -> u8 {
        self.tab
    }

    /// Raw tab-name bytes.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Raw icon bytes.
    #[must_use]
    pub const fn icon(&self) -> &WireCString {
        &self.icon
    }

    /// Returns checked body length including both `CString` terminators.
    ///
    /// # Errors
    /// Returns [`GuildError::Primitive`] for invalid `CString` storage or
    /// [`GuildError::LengthOverflow`] for checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        let length = add_length(
            9,
            string_len("guild-bank tab name", &self.name, None)?,
            "guild-bank tab name",
        )?;
        add_length(
            length,
            string_len("guild-bank tab icon", &self.icon, None)?,
            "guild-bank tab icon",
        )
    }

    /// Encodes GUID, tab, and two raw-byte C strings.
    ///
    /// The complete size is validated before output allocation; failed
    /// encoding exposes no partial output.
    ///
    /// # Errors
    /// Returns [`GuildError::Primitive`], [`GuildError::LengthOverflow`], or
    /// [`GuildError::Write`].
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_guid(&mut writer, self.banker)?;
        writer.write_u8(self.tab)?;
        write_string(&mut writer, "guild-bank tab name", &self.name, None)?;
        write_string(&mut writer, "guild-bank tab icon", &self.icon, None)?;
        Ok(writer.finish())
    }

    /// Decodes a complete tab update and retains arbitrary string bytes.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation, missing terminators, or
    /// trailing bytes; allocation failures remain typed.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let banker = read_guid(&mut reader)?;
        let tab = reader.read_u8()?;
        let name = read_string(&mut reader, None)?;
        let icon = read_string(&mut reader, None)?;
        reader.finish()?;
        Ok(Self::new(banker, tab, name, icon))
    }
}
