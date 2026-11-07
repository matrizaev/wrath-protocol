//! Server-to-client text-emote notification body.

use super::ChatError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// How `SMSG_TEXT_EMOTE`'s u32 name count covers its NUL terminator.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum TextEmoteNameLength {
    /// Count covers name bytes only; NUL follows counted bytes.
    ContentBytes,
    /// Count includes the final NUL byte.
    IncludesTerminator,
}

/// Server-to-client text-emote notification (`SMSG_TEXT_EMOTE`, opcode `0x0105`).
///
/// Body is a full GUID, two raw little-endian u32 values, a u32 name-byte
/// count, and a NUL-terminated raw-byte name. Native build 12340 consumes the
/// declared number of bytes and then uses the resulting pointer as a C string;
/// it therefore accepts both count conventions represented by
/// [`TextEmoteNameLength`]. No native end-of-body check is established.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTextEmote {
    guid: Guid,
    text_emote: u32,
    emote: u32,
    name: WireCString,
    name_length: u32,
    name_length_mode: TextEmoteNameLength,
}

impl SmsgTextEmote {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0105;

    /// Creates a notification with explicit, evidenced name-count convention.
    ///
    /// # Errors
    /// Returns [`ChatError::NameLengthOutOfRange`] if selected name count does
    /// not fit its native u32 field.
    pub fn new(
        guid: Guid,
        text_emote: u32,
        emote: u32,
        name: WireCString,
        name_length_mode: TextEmoteNameLength,
    ) -> Result<Self, ChatError> {
        let content_length = name.as_bytes().len();
        let count = match name_length_mode {
            TextEmoteNameLength::ContentBytes => content_length,
            TextEmoteNameLength::IncludesTerminator => {
                content_length
                    .checked_add(1)
                    .ok_or(ChatError::NameLengthOutOfRange {
                        actual: content_length,
                    })?
            }
        };
        let name_length =
            u32::try_from(count).map_err(|_| ChatError::NameLengthOutOfRange { actual: count })?;
        Ok(Self {
            guid,
            text_emote,
            emote,
            name,
            name_length,
            name_length_mode,
        })
    }

    /// Returns full target GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw text-emote selector.
    #[must_use]
    pub const fn text_emote(&self) -> u32 {
        self.text_emote
    }

    /// Returns raw emote selector.
    #[must_use]
    pub const fn emote(&self) -> u32 {
        self.emote
    }

    /// Returns name bytes without their NUL terminator.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Returns how the preserved u32 name count covers its terminator.
    pub const fn name_length_mode(&self) -> TextEmoteNameLength {
        self.name_length_mode
    }

    /// Decodes one complete body, accepting both native-compatible count forms.
    ///
    /// A count that ends on NUL includes that terminator. Otherwise the count
    /// covers content bytes and one NUL must follow. Interior NULs are rejected
    /// because the field is consumed as a C string. Trailing bytes are rejected
    /// by this complete-body API; native EOF policy is not established.
    ///
    /// # Errors
    /// Returns truncation, invalid-terminator, trailing-byte, allocation, or
    /// count-conversion errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let guid = Guid::new(reader.read_u64_le()?);
        let text_emote = reader.read_u32_le()?;
        let emote = reader.read_u32_le()?;
        let name_length = reader.read_u32_le()?;
        let count = usize::try_from(name_length).map_err(|_| {
            ChatError::Read(ReadError::LengthOverflow {
                field: "SMSG_TEXT_EMOTE name count",
            })
        })?;
        let counted_name = reader.take(count)?;
        let (name_bytes, name_length_mode) = if counted_name.last() == Some(&0) {
            let content_length =
                count
                    .checked_sub(1)
                    .ok_or(ChatError::Read(ReadError::LengthOverflow {
                        field: "SMSG_TEXT_EMOTE counted name",
                    }))?;
            let content = counted_name.get(..content_length).ok_or(ChatError::Read(
                ReadError::LengthOverflow {
                    field: "SMSG_TEXT_EMOTE counted name boundary",
                },
            ))?;
            (content, TextEmoteNameLength::IncludesTerminator)
        } else {
            let actual = reader.read_u8()?;
            if actual != 0 {
                return Err(ChatError::InvalidNameTerminator { actual });
            }
            (counted_name, TextEmoteNameLength::ContentBytes)
        };
        let name = WireCString::try_from_bytes(name_bytes)?;
        Ok(Self {
            guid,
            text_emote,
            emote,
            name,
            name_length,
            name_length_mode,
        })
    }

    /// Returns checked complete body length.
    ///
    /// Both supported count conventions use identical total byte lengths.
    ///
    /// # Errors
    /// Returns a typed size error if checked arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        20_usize
            .checked_add(self.name.encoded_nul_len()?)
            .ok_or(ChatError::LengthOverflow {
                field: "SMSG_TEXT_EMOTE body",
            })
    }

    /// Encodes the selected count convention and NUL-terminated raw-byte name.
    ///
    /// # Errors
    /// Returns a typed size or allocation error. No partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.text_emote)?;
        writer.write_u32_le(self.emote)?;
        writer.write_u32_le(self.name_length)?;
        self.name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
