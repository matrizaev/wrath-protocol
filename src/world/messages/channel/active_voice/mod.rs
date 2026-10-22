use super::{ChannelError, checked_add_len, cstring_wire_len, read_cstring, write_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Active voice-channel selection (`CMSG_SET_ACTIVE_VOICE_CHANNEL`, opcode `0x03D3`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetActiveVoiceChannel {
    session_type: u32,
    channel_name: WireCString,
}

impl CmsgSetActiveVoiceChannel {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03D3;

    /// Constructs selection request.
    pub fn new(session_type: u32, channel_name: WireCString) -> Self {
        Self {
            session_type,
            channel_name,
        }
    }

    /// Raw session-type word.
    #[must_use]
    pub const fn session_type(&self) -> u32 {
        self.session_type
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Decodes `session_type:u32, channel_name:CString`.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let session_type = reader.read_u32_le()?;
        let channel_name = read_cstring(&mut reader)?;
        reader.finish()?;
        Ok(Self {
            session_type,
            channel_name,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        let name_len = cstring_wire_len(&self.channel_name, "channel name", None)?;
        checked_add_len(4, name_len, "active voice-channel body")
    }

    /// Encodes raw session-type word and channel `CString`.
    ///
    /// # Errors
    /// Returns allocation or checked-size errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.session_type)?;
        write_cstring(&self.channel_name, &mut writer)?;
        Ok(writer.finish())
    }
}
