use super::GuildError;
use super::wire::{read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client guild-leader transfer request (`0x0090`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildLeader {
    player_name: WireCString,
}

impl CmsgGuildLeader {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0090;

    /// Creates a request after the native 49-byte name-buffer check.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when name exceeds 48 content bytes.
    pub fn try_new(player_name: WireCString) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("guild leader name", &player_name, 48)?;
        Ok(Self { player_name })
    }

    /// Target-name bytes excluding the wire terminator.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Decodes one complete `CString` body bounded by the native sender's 48-byte name limit.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let player_name = read_string(&mut reader, Some(48))?;
        reader.finish()?;
        Self::try_new(player_name)
    }

    /// Exact encoded `CString` body length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for names over 48 bytes or
    /// [`GuildError::LengthOverflow`] if encoded length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        string_len("guild leader name", &self.player_name, Some(48))
    }

    /// Encodes the target-name `CString` without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(
            &mut writer,
            "guild leader name",
            &self.player_name,
            Some(48),
        )?;
        Ok(writer.finish())
    }
}
