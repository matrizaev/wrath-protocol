//! Wire message: `MSG_GUILD_BANK_LOG_QUERY`, C→S, opcode `0x03EE`.

use super::super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client `0x03EE`: request log entries for one tab.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankLogQuery {
    tab: u8,
}

impl CmsgGuildBankLogQuery {
    /// World opcode.
    pub const OPCODE: u32 = 0x03EE;

    /// Creates a log query without applying tab-range policy.
    pub const fn new(tab: u8) -> Self {
        Self { tab }
    }

    /// Raw tab index.
    #[must_use]
    pub const fn tab(&self) -> u8 {
        self.tab
    }

    /// Returns the encoded body length, always one byte.
    ///
    /// # Errors
    /// This fixed-size body cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(1)
    }

    /// Encodes the tab byte.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.tab)?;
        Ok(writer.finish())
    }

    /// Decodes a complete one-byte log query.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let tab = reader.read_u8()?;
        reader.finish()?;
        Ok(Self::new(tab))
    }
}
