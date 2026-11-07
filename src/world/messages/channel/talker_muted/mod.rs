use super::ChannelError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Talker mute notification (`SMSG_VOICE_SET_TALKER_MUTED`, opcode `0x03A2`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgVoiceSetTalkerMuted {
    /// Full player GUID.
    pub player: Guid,
    /// Raw status byte. Native passes `muted_value == 0` to its local mute action.
    pub muted_value: u8,
}

impl SmsgVoiceSetTalkerMuted {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03A2;

    /// Decodes `player:u64, muted_value:u8`.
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
        let player = Guid::new(reader.read_u64_le()?);
        let muted_value = reader.read_u8()?;
        Ok(Self {
            player,
            muted_value,
        })
    }

    /// Returns fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes full GUID and raw status byte.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.player.value())?;
        writer.write_u8(self.muted_value)?;
        Ok(writer.finish())
    }
}
