//! Wire message: `CMSG_GUILD_BANKER_ACTIVATE`, C→S, opcode `0x03E6`.

use super::super::GuildError;
use super::super::wire::{read_bool, read_guid, write_bool, write_guid};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client `0x03E6`: guild-banker activation request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankerActivate {
    banker: Guid,
    full_update: bool,
}

impl CmsgGuildBankerActivate {
    /// World opcode.
    pub const OPCODE: u32 = 0x03E6;

    /// Creates an activation request.
    pub const fn new(banker: Guid, full_update: bool) -> Self {
        Self {
            banker,
            full_update,
        }
    }

    /// Banker GUID.
    pub const fn banker(&self) -> Guid {
        self.banker
    }

    /// Whether client requests a full update.
    #[must_use]
    pub const fn full_update(&self) -> bool {
        self.full_update
    }

    /// Returns the encoded body length, always nine bytes.
    ///
    /// # Errors
    /// This fixed-size body cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(9)
    }

    /// Encodes GUID and canonical one-byte bool.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_guid(&mut writer, self.banker)?;
        write_bool(&mut writer, self.full_update)?;
        Ok(writer.finish())
    }

    /// Decodes a complete activation body and rejects noncanonical bools or suffixes.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation/trailing bytes or
    /// [`GuildError::InvalidBoolean`] for a bool byte other than zero or one.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let banker = read_guid(&mut reader)?;
        let full_update = read_bool(&mut reader, "guild-bank full-update")?;
        reader.finish()?;
        Ok(Self::new(banker, full_update))
    }
}
