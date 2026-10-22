use super::ChannelError;
use super::voice_control::VoiceControl;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Voice-session enable request (`CMSG_VOICE_SESSION_ENABLE`, opcode `0x03AF`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgVoiceSessionEnable {
    /// Independent raw voice and microphone setting octets.
    pub control: VoiceControl,
}

impl CmsgVoiceSessionEnable {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03AF;

    /// Decodes `voice_enabled:u8, microphone_enabled:u8`, preserving raw bytes.
    ///
    /// The native client emits canonical zero/one values, but the server-side
    /// reader consumes raw octets without validating them.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let voice_enabled = reader.read_u8()?;
        let microphone_enabled = reader.read_u8()?;
        reader.finish()?;
        Ok(Self {
            control: VoiceControl {
                voice_enabled,
                microphone_enabled,
            },
        })
    }

    /// Returns fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        2
    }

    /// Encodes the two raw control octets without normalization.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(2)?;
        writer.write_u8(self.control.voice_enabled)?;
        writer.write_u8(self.control.microphone_enabled)?;
        Ok(writer.finish())
    }
}
