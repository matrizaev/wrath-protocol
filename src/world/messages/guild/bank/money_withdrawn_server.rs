//! Wire message: `MSG_GUILD_BANK_MONEY_WITHDRAWN`, S→C, opcode `0x03FE`.

use super::super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server `0x03FE`: reports remaining guild-bank withdrawal amount.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildBankMoneyWithdrawn {
    remaining: u32,
}

impl SmsgGuildBankMoneyWithdrawn {
    /// World opcode.
    pub const OPCODE: u16 = 0x03FE;

    /// Creates a response without applying quota policy.
    pub const fn new(remaining: u32) -> Self {
        Self { remaining }
    }

    /// Raw remaining-withdrawal value.
    #[must_use]
    pub const fn remaining(&self) -> u32 {
        self.remaining
    }

    /// Returns the encoded body length, always four bytes.
    ///
    /// # Errors
    /// This fixed-size body cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(4)
    }

    /// Encodes the u32 response.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.remaining)?;
        Ok(writer.finish())
    }

    /// Decodes one complete u32 response.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let remaining = reader.read_u32_le()?;
        Ok(Self::new(remaining))
    }
}
