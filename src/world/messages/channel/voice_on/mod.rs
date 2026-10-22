use super::{ChannelError, cstring_wire_len, read_cstring, write_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Channel voice-on request (`CMSG_CHANNEL_VOICE_ON`, opcode `0x03D6`).
///
/// Native client writes one channel `CString`; wowm's empty-body candidate and
/// `AzerothCore`'s body-ignoring handler do not match this sender.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgChannelVoiceOn {
    channel_name: WireCString,
}

impl CmsgChannelVoiceOn {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03D6;

    /// Constructs request for `channel_name`.
    pub fn new(channel_name: WireCString) -> Self {
        Self { channel_name }
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Decodes one `channel_name:CString` body.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let channel_name = read_cstring(&mut reader)?;
        reader.finish()?;
        Ok(Self { channel_name })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        cstring_wire_len(&self.channel_name, "channel name", None)
    }

    /// Encodes one NUL-terminated channel name.
    ///
    /// # Errors
    /// Returns allocation or checked-size errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_cstring(&self.channel_name, &mut writer)?;
        Ok(writer.finish())
    }
}
