use super::ChannelError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Voice-ignore deletion (`CMSG_DEL_VOICE_IGNORE`, opcode `0x03DC`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDelVoiceIgnore {
    /// Full player GUID sent in the request.
    pub player: Guid,
}

impl CmsgDelVoiceIgnore {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03DC;

    /// Decodes one full little-endian GUID body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let player = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { player })
    }

    /// Returns fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes one full little-endian GUID.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }
}
