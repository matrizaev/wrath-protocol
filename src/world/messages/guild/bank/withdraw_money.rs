//! Wire message: `CMSG_GUILD_BANK_WITHDRAW_MONEY`, C→S, opcode `0x03ED`.

use super::super::GuildError;
use super::super::wire::{read_guid, write_guid};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client `0x03ED`: withdraw guild-bank money.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankWithdrawMoney {
    banker: Guid,
    amount: u32,
}

impl CmsgGuildBankWithdrawMoney {
    /// World opcode.
    pub const OPCODE: u32 = 0x03ED;

    /// Creates a withdrawal request without applying money-policy limits.
    pub const fn new(banker: Guid, amount: u32) -> Self {
        Self { banker, amount }
    }

    /// Banker GUID.
    pub const fn banker(&self) -> Guid {
        self.banker
    }

    /// Raw copper amount.
    #[must_use]
    pub const fn amount(&self) -> u32 {
        self.amount
    }

    /// Returns the encoded body length, always twelve bytes.
    ///
    /// # Errors
    /// This fixed-size body cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(12)
    }

    /// Encodes GUID and u32 amount.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_guid(&mut writer, self.banker)?;
        writer.write_u32_le(self.amount)?;
        Ok(writer.finish())
    }

    /// Decodes a complete withdrawal body.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let banker = read_guid(&mut reader)?;
        let amount = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self::new(banker, amount))
    }
}
