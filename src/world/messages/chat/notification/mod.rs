//! Notification (`SMSG_NOTIFICATION`, opcode `0x01CB`).

use super::{ChatError, validate_native_c_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const NOTIFICATION_MAX_WIRE_LEN: usize = 4096;

/// Server notification containing one raw NUL-terminated byte string.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgNotification {
    notification: WireCString,
}

impl SmsgNotification {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01CB;

    /// Constructs notification if string fits native 4096-byte wire capacity.
    ///
    /// # Errors
    /// Returns [`ChatError::NativeCStringTooLong`] when encoded string exceeds
    /// native destination capacity, including its terminator.
    pub fn try_new(notification: WireCString) -> Result<Self, ChatError> {
        validate_native_c_string(
            &notification,
            "notification text",
            NOTIFICATION_MAX_WIRE_LEN,
        )?;
        Ok(Self { notification })
    }

    /// Notification bytes, excluding wire NUL.
    #[must_use]
    pub const fn notification(&self) -> &WireCString {
        &self.notification
    }

    /// Decodes one native-bounded `CString` body.
    ///
    /// Native `Packet_SMSG_NOTIFICATION` calls `CDataStore::GetString` with a
    /// 4096-byte destination, including the NUL terminator.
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
        let notification = WireCString::try_from_bytes(
            reader.c_string_with_wire_limit(NOTIFICATION_MAX_WIRE_LEN)?,
        )?;
        Ok(Self { notification })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native-capacity or checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        validate_native_c_string(
            &self.notification,
            "notification text",
            NOTIFICATION_MAX_WIRE_LEN,
        )?;
        Ok(self.notification.encoded_nul_len()?)
    }

    /// Encodes one `CString` body.
    ///
    /// # Errors
    /// Returns native-capacity, allocation, or checked-length errors. No
    /// partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.notification.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
