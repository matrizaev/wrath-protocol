//! Client-to-server general chat request body.

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client-to-server chat request (`CMSG_MESSAGECHAT`, opcode `0x0095`).
///
/// Body is raw little-endian u32 chat type and language, an optional
/// NUL-terminated target for chat types 7 (whisper) and 17 (channel), then a
/// NUL-terminated message. Other chat-type values are preserved and have no
/// target field in the native client sender path.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMessageChat {
    chat_type: u32,
    language: u32,
    target: Option<WireCString>,
    message: WireCString,
}

impl CmsgMessageChat {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0095;

    /// Raw chat-type selector for whisper's conditional target string.
    pub const WHISPER_CHAT_TYPE: u32 = 7;

    /// Raw chat-type selector for channel's conditional target string.
    pub const CHANNEL_CHAT_TYPE: u32 = 17;

    /// Creates a request while preserving raw selectors and byte strings.
    ///
    /// A target is required exactly for chat types 7 and 17. This is the
    /// conditional layout emitted by the native client, not chat eligibility
    /// or catalog validation.
    ///
    /// # Errors
    /// Returns [`ChatError::InvalidTargetPresence`] when target presence does
    /// not match the selected wire layout.
    pub fn new(
        chat_type: u32,
        language: u32,
        target: Option<WireCString>,
        message: WireCString,
    ) -> Result<Self, ChatError> {
        let expected = Self::target_required(chat_type);
        let actual = target.is_some();
        if expected != actual {
            return Err(ChatError::InvalidTargetPresence {
                chat_type,
                expected,
                actual,
            });
        }
        Ok(Self {
            chat_type,
            language,
            target,
            message,
        })
    }

    /// Returns the raw chat-type selector.
    #[must_use]
    pub const fn chat_type(&self) -> u32 {
        self.chat_type
    }

    /// Returns the raw language selector.
    #[must_use]
    pub const fn language(&self) -> u32 {
        self.language
    }

    /// Returns the optional target/channel bytes without their NUL terminator.
    #[must_use]
    pub fn target(&self) -> Option<&WireCString> {
        self.target.as_ref()
    }

    /// Returns message bytes without their NUL terminator.
    #[must_use]
    pub const fn message(&self) -> &WireCString {
        &self.message
    }

    /// Decodes one complete body using native chat-type target selection.
    ///
    /// Unknown chat-type values are retained and decoded with no target field.
    /// Trailing bytes are rejected; native client EOF policy is not established.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, or trailing-byte errors, or an
    /// allocation error while owning a string field.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let chat_type = reader.read_u32_le()?;
        let language = reader.read_u32_le()?;
        let target = if Self::target_required(chat_type) {
            Some(WireCString::try_from_bytes(reader.c_string()?)?)
        } else {
            None
        };
        let message = WireCString::try_from_bytes(reader.c_string()?)?;
        reader.finish()?;
        Ok(Self {
            chat_type,
            language,
            target,
            message,
        })
    }

    /// Returns checked complete body length, including NUL terminators.
    ///
    /// # Errors
    /// Returns a typed length error if checked arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        let mut length = 8_usize;
        if let Some(target) = &self.target {
            length =
                length
                    .checked_add(target.encoded_nul_len()?)
                    .ok_or(ChatError::LengthOverflow {
                        field: "CMSG_MESSAGECHAT target body",
                    })?;
        }
        length
            .checked_add(self.message.encoded_nul_len()?)
            .ok_or(ChatError::LengthOverflow {
                field: "CMSG_MESSAGECHAT body",
            })
    }

    /// Encodes raw selectors and the selected NUL-terminated strings.
    ///
    /// # Errors
    /// Returns a typed size or allocation error. No partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.chat_type)?;
        writer.write_u32_le(self.language)?;
        if let Some(target) = &self.target {
            target.write_terminated(&mut writer)?;
        }
        self.message.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }

    const fn target_required(chat_type: u32) -> bool {
        matches!(chat_type, Self::WHISPER_CHAT_TYPE | Self::CHANNEL_CHAT_TYPE)
    }
}
