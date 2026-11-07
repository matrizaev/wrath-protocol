use super::{
    CHANNEL_NAME_MAX_WIRE_LEN, ChannelError, cstring_wire_len, read_native_cstring, write_cstring,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Available voice-channel notification (`SMSG_AVAILABLE_VOICE_CHANNEL`, opcode `0x03DA`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAvailableVoiceChannel {
    session: Guid,
    session_type: u8,
    channel_name: WireCString,
    player: Guid,
}

impl SmsgAvailableVoiceChannel {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03DA;

    /// Constructs notification.
    ///
    /// # Errors
    /// Returns native CString-capacity errors.
    pub fn try_new(
        session: Guid,
        session_type: u8,
        channel_name: WireCString,
        player: Guid,
    ) -> Result<Self, ChannelError> {
        cstring_wire_len(
            &channel_name,
            "available voice-channel name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        Ok(Self {
            session,
            session_type,
            channel_name,
            player,
        })
    }

    /// Full session identifier.
    pub const fn session(&self) -> Guid {
        self.session
    }

    /// Raw voice-session type byte.
    #[must_use]
    pub const fn session_type(&self) -> u8 {
        self.session_type
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Full player GUID.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Decodes `session:u64, type:u8, name:CString, player:u64`.
    ///
    /// The native name destination is 128 bytes including NUL.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, native-string, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChannelError> {
        let session = Guid::new(reader.read_u64_le()?);
        let session_type = reader.read_u8()?;
        let channel_name = read_native_cstring(reader, CHANNEL_NAME_MAX_WIRE_LEN)?;
        let player = Guid::new(reader.read_u64_le()?);
        Ok(Self {
            session,
            session_type,
            channel_name,
            player,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native CString-capacity or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        let name_len = cstring_wire_len(
            &self.channel_name,
            "available voice-channel name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        17_usize
            .checked_add(name_len)
            .ok_or(ChannelError::LengthOverflow {
                field: "available voice-channel body",
            })
    }

    /// Encodes fields in native reader order.
    ///
    /// # Errors
    /// Returns native CString-capacity, allocation, or checked-size errors. No
    /// partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.session.value())?;
        writer.write_u8(self.session_type)?;
        write_cstring(&self.channel_name, &mut writer)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }
}
