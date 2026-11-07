//! Server status message (`SMSG_CHAT_SERVER_MESSAGE`, opcode `0x0291`).

use super::{ChatError, validate_native_c_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const SERVER_MESSAGE_MAX_WIRE_LEN: usize = 1024;

/// Server-message category retains raw u32 values outside known catalogs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgServerMessage {
    message_type: u32,
    message: WireCString,
}

impl SmsgServerMessage {
    /// Server-to-client `SMSG_CHAT_SERVER_MESSAGE` opcode.
    pub const OPCODE: u16 = 0x0291;

    /// Constructs server message if text fits native 1024-byte wire capacity.
    /// Numeric category remains unrestricted.
    ///
    /// # Errors
    /// Returns [`ChatError::NativeCStringTooLong`] when encoded text exceeds
    /// native destination capacity, including its terminator.
    pub fn try_new(message_type: u32, message: WireCString) -> Result<Self, ChatError> {
        validate_native_c_string(&message, "server message text", SERVER_MESSAGE_MAX_WIRE_LEN)?;
        Ok(Self {
            message_type,
            message,
        })
    }

    /// Raw server-message category.
    #[must_use]
    pub const fn message_type(&self) -> u32 {
        self.message_type
    }

    /// Message bytes excluding the wire NUL.
    #[must_use]
    pub const fn message(&self) -> &WireCString {
        &self.message
    }

    /// Decodes `message_type:u32, message:CString`.
    ///
    /// Native `CGChat::OnServerMessage` reads one u32 and calls
    /// `CDataStore::GetString` with a 1024-byte destination, including NUL.
    /// Message category values are preserved rather than checked against a
    /// catalog.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let message_type = reader.read_u32_le()?;
        let message = WireCString::try_from_bytes(
            reader.c_string_with_wire_limit(SERVER_MESSAGE_MAX_WIRE_LEN)?,
        )?;
        Ok(Self {
            message_type,
            message,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native-capacity or checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        validate_native_c_string(
            &self.message,
            "server message text",
            SERVER_MESSAGE_MAX_WIRE_LEN,
        )?;
        4_usize
            .checked_add(self.message.encoded_nul_len()?)
            .ok_or(ChatError::LengthOverflow {
                field: "server message body",
            })
    }

    /// Encodes complete server-message body.
    ///
    /// # Errors
    /// Returns native-capacity, allocation, or checked-length errors. No
    /// partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.message_type)?;
        self.message.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
