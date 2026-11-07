use super::ChannelError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Voice parental-control settings (`SMSG_VOICE_PARENTAL_CONTROLS`, opcode `0x03B1`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgVoiceParentalControls {
    /// Raw voice-chat parental-control octet.
    pub voice_chat_value: u8,
    /// Raw microphone parental-control octet.
    pub microphone_value: u8,
}

impl SmsgVoiceParentalControls {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03B1;

    /// Decodes `voice_chat_value:u8, microphone_value:u8`.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChannelError> {
        let voice_chat_value = reader.read_u8()?;
        let microphone_value = reader.read_u8()?;
        Ok(Self {
            voice_chat_value,
            microphone_value,
        })
    }

    /// Returns fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        2
    }

    /// Encodes both raw setting octets.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(2)?;
        writer.write_u8(self.voice_chat_value)?;
        writer.write_u8(self.microphone_value)?;
        Ok(writer.finish())
    }
}
