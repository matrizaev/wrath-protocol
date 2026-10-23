//! Wire message: `CMSG_GUILD_BANK_BUY_TAB`, C→S, opcode `0x03EA`.

use super::super::GuildError;
use super::super::wire::{read_guid, write_guid};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client `0x03EA`: buy a guild-bank tab.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankBuyTab {
    banker: Guid,
    tab: u8,
}

impl CmsgGuildBankBuyTab {
    /// World opcode.
    pub const OPCODE: u32 = 0x03EA;

    /// Creates a tab-buy request without applying tab policy.
    pub const fn new(banker: Guid, tab: u8) -> Self {
        Self { banker, tab }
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

    /// Returns the encoded body length, always nine bytes.
    ///
    /// # Errors
    /// This fixed-size body cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(9)
    }

    /// Encodes GUID and tab.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_guid(&mut writer, self.banker)?;
        writer.write_u8(self.tab)?;
        Ok(writer.finish())
    }

    /// Decodes a complete tab-buy body.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let banker = read_guid(&mut reader)?;
        let tab = reader.read_u8()?;
        reader.finish()?;
        Ok(Self::new(banker, tab))
    }
}
