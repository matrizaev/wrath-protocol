//! Channel-join request (`CMSG_JOIN_CHANNEL`, opcode `0x0097`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Joins channel using native channel ID, two metadata octets, and two C strings.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgJoinChannel {
    /// Raw channel identifier.
    pub channel_id: u32,
    /// First raw metadata octet.
    pub unknown1: u8,
    /// Second raw metadata octet.
    pub unknown2: u8,
    /// Channel-name bytes excluding the wire NUL.
    pub channel_name: WireCString,
    /// Channel-password bytes excluding the wire NUL.
    pub channel_password: WireCString,
}

impl CmsgJoinChannel {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0097;

    /// Decodes `channel_id:u32, unknown1:u8, unknown2:u8, name:CString, password:CString`.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let channel_id = reader.read_u32_le()?;
        let unknown1 = reader.read_u8()?;
        let unknown2 = reader.read_u8()?;
        let channel_name = WireCString::try_from_bytes(reader.c_string()?)?;
        let channel_password = WireCString::try_from_bytes(reader.c_string()?)?;
        reader.finish()?;
        Ok(Self {
            channel_id,
            unknown1,
            unknown2,
            channel_name,
            channel_password,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        let mut length = 6_usize;
        length = length
            .checked_add(self.channel_name.encoded_nul_len()?)
            .ok_or(ChatError::LengthOverflow {
                field: "channel join body",
            })?;
        length = length
            .checked_add(self.channel_password.encoded_nul_len()?)
            .ok_or(ChatError::LengthOverflow {
                field: "channel join body",
            })?;
        Ok(length)
    }

    /// Encodes complete body.
    ///
    /// # Errors
    /// Returns allocation or checked-length errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.channel_id)?;
        writer.write_u8(self.unknown1)?;
        writer.write_u8(self.unknown2)?;
        self.channel_name.write_terminated(&mut writer)?;
        self.channel_password.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
