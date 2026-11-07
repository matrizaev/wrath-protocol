//! Wire message `SMSG_RESUME_CAST_BAR` (S→C, opcode `0x014D`).

use super::SpellCastError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server cast-bar resume record (`SMSG_RESUME_CAST_BAR`, S→C).
///
/// Native handler reads two packed GUIDs followed by three u32 words. Their
/// application meanings are not established by reviewed native code, so this
/// type preserves neutral field names and every raw value. Body length is
/// 14–30 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgResumeCastBar {
    first_guid: Guid,
    second_guid: Guid,
    first_word: u32,
    second_word: u32,
    third_word: u32,
}

impl SmsgResumeCastBar {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x014D;

    /// Constructs the native record without assigning gameplay meanings.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(
        first_guid: Guid,
        second_guid: Guid,
        first_word: u32,
        second_word: u32,
        third_word: u32,
    ) -> Result<Self, SpellCastError> {
        Ok(Self {
            first_guid,
            second_guid,
            first_word,
            second_word,
            third_word,
        })
    }

    /// Returns first packed GUID.
    pub const fn first_guid(self) -> Guid {
        self.first_guid
    }

    /// Returns second packed GUID.
    pub const fn second_guid(self) -> Guid {
        self.second_guid
    }

    /// Returns first raw u32 word.
    #[must_use]
    pub const fn first_word(self) -> u32 {
        self.first_word
    }

    /// Returns second raw u32 word.
    #[must_use]
    pub const fn second_word(self) -> u32 {
        self.second_word
    }

    /// Returns third raw u32 word.
    #[must_use]
    pub const fn third_word(self) -> u32 {
        self.third_word
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation, packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let first_guid = Guid::read_packed(reader)?;
        let second_guid = Guid::read_packed(reader)?;
        let first_word = reader.read_u32_le()?;
        let second_word = reader.read_u32_le()?;
        let third_word = reader.read_u32_le()?;
        Self::try_new(first_guid, second_guid, first_word, second_word, third_word)
    }

    /// Returns exact encoded length: both packed GUID widths plus 12 bytes.
    ///
    /// # Errors
    /// Returns checked-size error if length arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        self.first_guid
            .encoded_packed_len()
            .checked_add(self.second_guid.encoded_packed_len())
            .and_then(|length| length.checked_add(12))
            .ok_or(SpellCastError::LengthOverflow {
                field: "resume cast bar body",
            })
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns packed-GUID or output-buffer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.first_guid.write_packed(&mut writer)?;
        self.second_guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.first_word)?;
        writer.write_u32_le(self.second_word)?;
        writer.write_u32_le(self.third_word)?;
        Ok(writer.finish())
    }
}
