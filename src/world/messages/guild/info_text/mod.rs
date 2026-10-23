use super::GuildError;
use super::wire::{read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client guild information-text update (`0x02FC`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildInfoText {
    info: WireCString,
}

impl CmsgGuildInfoText {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x02FC;

    /// Creates a request after the native 2,004-byte info buffer check.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when info exceeds 2,003 content bytes.
    pub fn try_new(info: WireCString) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("guild info text", &info, 2_003)?;
        Ok(Self { info })
    }

    /// Guild-info bytes excluding the wire terminator.
    #[must_use]
    pub const fn info(&self) -> &WireCString {
        &self.info
    }

    /// Decodes one complete `CString` body bounded by the native 2,004-byte buffer.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let info = read_string(&mut reader, Some(2_003))?;
        reader.finish()?;
        Self::try_new(info)
    }

    /// Exact encoded `CString` body length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for a value over 2,003 bytes or
    /// [`GuildError::LengthOverflow`] if encoded length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        string_len("guild info text", &self.info, Some(2_003))
    }

    /// Encodes the guild-info `CString` without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(&mut writer, "guild info text", &self.info, Some(2_003))?;
        Ok(writer.finish())
    }
}
