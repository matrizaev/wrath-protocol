use super::ChannelError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Voice-chat status notification (`SMSG_VOICE_CHAT_STATUS`, opcode `0x03E3`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgVoiceChatStatus {
    /// Raw voice-chat status octet.
    pub status: u8,
}

impl SmsgVoiceChatStatus {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03E3;

    /// Decodes one `status:u8` body.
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
        Ok(Self {
            status: reader.read_u8()?,
        })
    }

    /// Returns fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes raw status octet.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.status)?;
        Ok(writer.finish())
    }
}
