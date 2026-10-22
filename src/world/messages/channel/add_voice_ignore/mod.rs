use super::{ChannelError, cstring_wire_len, read_cstring, write_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Voice-ignore addition (`CMSG_ADD_VOICE_IGNORE`, opcode `0x03DB`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAddVoiceIgnore {
    player_name: WireCString,
}

impl CmsgAddVoiceIgnore {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03DB;

    /// Constructs request for `player_name`.
    pub fn new(player_name: WireCString) -> Self {
        Self { player_name }
    }

    /// Player-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Decodes one `player_name:CString` body.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let player_name = read_cstring(&mut reader)?;
        reader.finish()?;
        Ok(Self { player_name })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        cstring_wire_len(&self.player_name, "player name", None)
    }

    /// Encodes one NUL-terminated player name.
    ///
    /// # Errors
    /// Returns allocation or checked-size errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_cstring(&self.player_name, &mut writer)?;
        Ok(writer.finish())
    }
}
