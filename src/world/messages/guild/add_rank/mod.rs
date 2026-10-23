use super::GuildError;
use super::wire::{read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client guild-rank creation request (`0x0232`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildAddRank {
    name: WireCString,
}

impl CmsgGuildAddRank {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0232;

    /// Creates a request after the native 64-byte rank-name buffer check.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when name exceeds 63 content bytes.
    pub fn try_new(name: WireCString) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("rank name", &name, 63)?;
        Ok(Self { name })
    }

    /// Rank-name bytes excluding the wire terminator.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Decodes one complete `CString` body bounded by the native 64-byte rank-name buffer.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let name = read_string(&mut reader, Some(63))?;
        reader.finish()?;
        Self::try_new(name)
    }

    /// Exact encoded `CString` body length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for a name over 63 bytes or
    /// [`GuildError::LengthOverflow`] if encoded length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        string_len("rank name", &self.name, Some(63))
    }

    /// Encodes the rank-name `CString` without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(&mut writer, "rank name", &self.name, Some(63))?;
        Ok(writer.finish())
    }
}
