use super::ChannelError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Voice-session leave notification (`SMSG_VOICE_SESSION_LEAVE`, opcode `0x039F`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgVoiceSessionLeave {
    /// Full talker GUID.
    pub talker: Guid,
    /// Full voice-session GUID.
    pub session: Guid,
}

impl SmsgVoiceSessionLeave {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x039F;

    /// Decodes `talker:u64, session:u64`.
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
        let talker = Guid::new(reader.read_u64_le()?);
        let session = Guid::new(reader.read_u64_le()?);
        Ok(Self { talker, session })
    }

    /// Returns fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        16
    }

    /// Encodes talker and session as full little-endian GUIDs.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_u64_le(self.talker.value())?;
        writer.write_u64_le(self.session.value())?;
        Ok(writer.finish())
    }
}
