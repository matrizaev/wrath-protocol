//! Channel-leave request (`CMSG_LEAVE_CHANNEL`, opcode `0x0098`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Leaves channel identified by its raw channel ID and name.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLeaveChannel {
    /// Raw channel identifier.
    pub channel_id: u32,
    /// Channel-name bytes excluding the wire NUL.
    pub channel_name: WireCString,
}

impl CmsgLeaveChannel {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0098;

    /// Decodes `channel_id:u32, channel_name:CString`.
    ///
    /// Native `InternalLeaveChannel` writes both fields; this overrides the
    /// pinned wowm candidate that omits the channel ID.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let channel_id = reader.read_u32_le()?;
        let channel_name = WireCString::try_from_bytes(reader.c_string()?)?;
        reader.finish()?;
        Ok(Self {
            channel_id,
            channel_name,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        4_usize
            .checked_add(self.channel_name.encoded_nul_len()?)
            .ok_or(ChatError::LengthOverflow {
                field: "channel leave body",
            })
    }

    /// Encodes complete body.
    ///
    /// # Errors
    /// Returns allocation or checked-length errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.channel_id)?;
        self.channel_name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
