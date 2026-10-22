//! Client-to-server general chat request body.

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client-to-server chat request (`CMSG_MESSAGECHAT`, opcode `0x0095`).
///
/// Body is raw little-endian u32 chat type and language, followed by a
/// NUL-terminated message. Chat types 7 (whisper) and 17 (channel) include a
/// required target `CString` first. Type 47 (Battle.net) has either no target or
/// a target `CString` first on the native direct and throttled sender paths.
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
    pub const OPCODE: u32 = 0x0095;

    /// Raw chat-type selector for whisper's conditional target string.
    pub const WHISPER_CHAT_TYPE: u32 = 7;

    /// Raw chat-type selector for channel's required target string.
    pub const CHANNEL_CHAT_TYPE: u32 = 17;

    /// Raw chat-type selector for Battle.net's optional throttled target string.
    pub const BATTLENET_CHAT_TYPE: u32 = 0x2F;

    /// Creates a request while preserving raw selectors and byte strings.
    ///
    /// A target is required for chat types 7 and 17, optional for type 47,
    /// and absent for other raw types. Type 47 supports both native client
    /// paths: direct sends omit target, while throttled sends include it.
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
        let target_is_valid = if expected {
            actual
        } else {
            !actual || chat_type == Self::BATTLENET_CHAT_TYPE
        };
        if !target_is_valid {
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
    /// Type 47 is decoded as target-plus-message when two `CStrings` remain, or
    /// as message-only when one `CString` remains. A throttled-form body truncated
    /// immediately after its target is indistinguishable from a direct message
    /// containing those same bytes, so it decodes as message-only. Unknown chat
    /// types are retained with no target field. Trailing bytes are rejected;
    /// native client EOF policy is not established.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, or trailing-byte errors, or an
    /// allocation error while owning a string field.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let chat_type = reader.read_u32_le()?;
        let language = reader.read_u32_le()?;
        let (target, message) = if Self::target_required(chat_type) {
            let target = WireCString::try_from_bytes(reader.c_string()?)?;
            let message = WireCString::try_from_bytes(reader.c_string()?)?;
            (Some(target), message)
        } else if chat_type == Self::BATTLENET_CHAT_TYPE {
            let first = WireCString::try_from_bytes(reader.c_string()?)?;
            if reader.remaining()? > 0 {
                let message = WireCString::try_from_bytes(reader.c_string()?)?;
                (Some(first), message)
            } else {
                (None, first)
            }
        } else {
            (None, WireCString::try_from_bytes(reader.c_string()?)?)
        };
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
