//! Wire message: `CMSG_GUILD_BANK_QUERY_TAB`, C→S, opcode `0x03E7`.

use super::super::GuildError;
use super::super::wire::{read_bool, read_guid, write_bool, write_guid};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client `0x03E7`: request one guild-bank tab.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankQueryTab {
    banker: Guid,
    tab: u8,
    full_update: bool,
}

impl CmsgGuildBankQueryTab {
    /// World opcode.
    pub const OPCODE: u32 = 0x03E7;

    /// Creates a tab-query request without applying tab-range policy.
    pub const fn new(banker: Guid, tab: u8, full_update: bool) -> Self {
        Self {
            banker,
            tab,
            full_update,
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

    /// Whether client requests a full update.
    #[must_use]
    pub const fn full_update(&self) -> bool {
        self.full_update
    }

    /// Returns the encoded body length, always ten bytes.
    ///
    /// # Errors
    /// This fixed-size body cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(10)
    }

    /// Encodes GUID, tab, and canonical one-byte bool.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_guid(&mut writer, self.banker)?;
        writer.write_u8(self.tab)?;
        write_bool(&mut writer, self.full_update)?;
        Ok(writer.finish())
    }

    /// Decodes one complete tab-query body.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation/trailing bytes or
    /// [`GuildError::InvalidBoolean`] for a bool byte other than zero or one.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let banker = read_guid(&mut reader)?;
        let tab = reader.read_u8()?;
        let full_update = read_bool(&mut reader, "guild-bank full-update")?;
        reader.finish()?;
        Ok(Self::new(banker, tab, full_update))
    }
}
