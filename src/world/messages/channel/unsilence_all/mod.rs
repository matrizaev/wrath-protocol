use super::{ChannelError, checked_add_len, cstring_wire_len, read_cstring, write_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Channel-wide voice-unsilence request (`CMSG_CHANNEL_UNSILENCE_ALL`, opcode `0x03CF`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgChannelUnsilenceAll {
    channel_name: WireCString,
    player_name: WireCString,
}

impl CmsgChannelUnsilenceAll {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03CF;

    /// Constructs request with channel and player names.
    pub fn new(channel_name: WireCString, player_name: WireCString) -> Self {
        Self {
            channel_name,
            player_name,
        }
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Player-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Decodes `channel_name:CString, player_name:CString`.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let channel_name = read_cstring(&mut reader)?;
        let player_name = read_cstring(&mut reader)?;
        reader.finish()?;
        Ok(Self {
            channel_name,
            player_name,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        let channel_len = cstring_wire_len(&self.channel_name, "channel name", None)?;
        let player_len = cstring_wire_len(&self.player_name, "player name", None)?;
        checked_add_len(channel_len, player_len, "channel voice unsilence-all body")
    }

    /// Encodes both NUL-terminated strings in wire order.
    ///
    /// # Errors
    /// Returns allocation or checked-size errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_cstring(&self.channel_name, &mut writer)?;
        write_cstring(&self.player_name, &mut writer)?;
        Ok(writer.finish())
    }
}
