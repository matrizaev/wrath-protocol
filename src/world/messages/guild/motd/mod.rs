use super::GuildError;
use super::wire::{read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client guild MOTD update request (`0x0091`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildMotd {
    motd: WireCString,
}

impl CmsgGuildMotd {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0091;

    /// Creates a request after the native 516-byte MOTD buffer check.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when MOTD exceeds 515 content bytes.
    pub fn try_new(motd: WireCString) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("MOTD", &motd, 515)?;
        Ok(Self { motd })
    }

    /// MOTD bytes excluding the wire terminator.
    #[must_use]
    pub const fn motd(&self) -> &WireCString {
        &self.motd
    }

    /// Decodes one complete `CString` body bounded by the native 516-byte buffer.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let motd = read_string(&mut reader, Some(515))?;
        reader.finish()?;
        Self::try_new(motd)
    }

    /// Exact encoded `CString` body length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for a value over 515 bytes or
    /// [`GuildError::LengthOverflow`] if encoded length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        string_len("MOTD", &self.motd, Some(515))
    }

    /// Encodes the MOTD `CString` without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(&mut writer, "MOTD", &self.motd, Some(515))?;
        Ok(writer.finish())
    }
}
