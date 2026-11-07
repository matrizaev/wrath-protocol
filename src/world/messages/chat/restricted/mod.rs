//! Chat-restricted notice (`SMSG_CHAT_RESTRICTED`, opcode `0x02FD`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw chat-restriction category octet.
///
/// Native client performs actions for values `0` through `3`; it reads other
/// octets without rejecting the message. Unknown values remain preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ChatRestrictionType(u8);

impl ChatRestrictionType {
    /// Ordinary chat restricted (`0`).
    pub const CHAT_RESTRICTED: Self = Self(0);
    /// Chat throttled (`1`).
    pub const CHAT_THROTTLED: Self = Self(1);
    /// User squelched (`2`).
    pub const USER_SQUELCHED: Self = Self(2);
    /// Yell restricted (`3`).
    pub const YELL_RESTRICTED: Self = Self(3);

    /// Constructs category while preserving any raw wire octet.
    pub const fn new(raw: u8) -> Self {
        Self(raw)
    }

    /// Returns raw category octet.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

impl From<u8> for ChatRestrictionType {
    /// Preserves the raw wire category, including unknown values.
    fn from(value: u8) -> Self {
        Self::new(value)
    }
}

impl From<ChatRestrictionType> for u8 {
    /// Returns the raw category octet.
    fn from(value: ChatRestrictionType) -> Self {
        value.value()
    }
}

/// One-byte native chat-restriction notice.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChatRestricted {
    restriction: ChatRestrictionType,
}

impl SmsgChatRestricted {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02FD;

    /// Constructs notice while preserving its raw category octet.
    pub const fn new(restriction: ChatRestrictionType) -> Self {
        Self { restriction }
    }

    /// Raw restriction category.
    pub const fn restriction(&self) -> ChatRestrictionType {
        self.restriction
    }

    /// Decodes one raw octet.
    ///
    /// Native `OnPlayerEvent` performs defined actions for values `0` through
    /// `3`; other values are read and otherwise ignored. This codec preserves
    /// all octets rather than promoting the handler's action switch to a wire
    /// validity restriction.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        Ok(Self::new(ChatRestrictionType::from(reader.read_u8()?)))
    }

    /// Fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes raw restriction category.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(u8::from(self.restriction))?;
        Ok(writer.finish())
    }
}
