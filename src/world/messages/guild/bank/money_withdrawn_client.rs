//! Wire message: `MSG_GUILD_BANK_MONEY_WITHDRAWN`, C→S, opcode `0x03FE`.

use super::super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client `0x03FE`: request the remaining guild-bank withdrawal amount.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankMoneyWithdrawn;

impl CmsgGuildBankMoneyWithdrawn {
    /// World opcode.
    pub const OPCODE: u32 = 0x03FE;

    /// Creates the empty request.
    pub const fn new() -> Self {
        Self
    }

    /// Returns the encoded body length, always zero.
    ///
    /// # Errors
    /// This empty body cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(0)
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }

    /// Decodes the complete empty body.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] when input contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }
}
