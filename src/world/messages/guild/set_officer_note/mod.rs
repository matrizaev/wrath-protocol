use super::GuildError;
use super::wire::{add_length, read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client officer guild-member note update (`0x0235`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildSetOfficerNote {
    player_name: WireCString,
    note: WireCString,
}

impl CmsgGuildSetOfficerNote {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0235;

    /// Creates a request after native target-name and note buffer checks.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when name exceeds 47 or note exceeds 127 content bytes.
    pub fn try_new(player_name: WireCString, note: WireCString) -> Result<Self, GuildError> {
        super::types::ensure_string_limit("officer-note target", &player_name, 47)?;
        super::types::ensure_string_limit("officer note", &note, 127)?;
        Ok(Self { player_name, note })
    }

    /// Target player-name `CString`.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Officer-note `CString`.
    #[must_use]
    pub const fn note(&self) -> &WireCString {
        &self.note
    }

    /// Decodes target-name and note using native 48-byte and 128-byte buffers.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let player_name = read_string(&mut reader, Some(47))?;
        let note = read_string(&mut reader, Some(127))?;
        reader.finish()?;
        Self::try_new(player_name, note)
    }

    /// Exact encoded length of both `CStrings`.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for native buffer overflow or
    /// [`GuildError::LengthOverflow`] if combined length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        add_length(
            string_len("officer-note target", &self.player_name, Some(47))?,
            string_len("officer note", &self.note, Some(127))?,
            "CMSG_GUILD_SET_OFFICER_NOTE body",
        )
    }

    /// Encodes target-name then officer note without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(
            &mut writer,
            "officer-note target",
            &self.player_name,
            Some(47),
        )?;
        write_string(&mut writer, "officer note", &self.note, Some(127))?;
        Ok(writer.finish())
    }
}
