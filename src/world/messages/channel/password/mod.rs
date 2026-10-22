use super::{ChannelError, checked_add_len, cstring_wire_len, read_cstring, write_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Channel-password change (`CMSG_CHANNEL_PASSWORD`, opcode `0x009C`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgChannelPassword {
    channel_name: WireCString,
    channel_password: WireCString,
}

impl CmsgChannelPassword {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x009C;

    /// Constructs request with channel name and replacement password.
    pub fn new(channel_name: WireCString, channel_password: WireCString) -> Self {
        Self {
            channel_name,
            channel_password,
        }
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Password bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_password(&self) -> &WireCString {
        &self.channel_password
    }

    /// Decodes `channel_name:CString, channel_password:CString`.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let channel_name = read_cstring(&mut reader)?;
        let channel_password = read_cstring(&mut reader)?;
        reader.finish()?;
        Ok(Self {
            channel_name,
            channel_password,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        let channel_len = cstring_wire_len(&self.channel_name, "channel name", None)?;
        let password_len = cstring_wire_len(&self.channel_password, "channel password", None)?;
        checked_add_len(channel_len, password_len, "channel password body")
    }

    /// Encodes both NUL-terminated strings in wire order.
    ///
    /// # Errors
    /// Returns allocation or checked-size errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_cstring(&self.channel_name, &mut writer)?;
        write_cstring(&self.channel_password, &mut writer)?;
        Ok(writer.finish())
    }
}
