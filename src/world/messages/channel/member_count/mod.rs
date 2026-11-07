use super::{
    CHANNEL_NAME_MAX_WIRE_LEN, ChannelError, cstring_wire_len, read_native_cstring, write_cstring,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Channel member-count response (`SMSG_CHANNEL_MEMBER_COUNT`, opcode `0x03D5`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChannelMemberCount {
    channel_name: WireCString,
    flags: u8,
    member_count: u32,
}

impl SmsgChannelMemberCount {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03D5;

    /// Constructs response with raw flags and count.
    ///
    /// # Errors
    /// Returns native CString-capacity errors.
    pub fn try_new(
        channel_name: WireCString,
        flags: u8,
        member_count: u32,
    ) -> Result<Self, ChannelError> {
        cstring_wire_len(
            &channel_name,
            "channel member-count name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        Ok(Self {
            channel_name,
            flags,
            member_count,
        })
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Raw channel flags.
    #[must_use]
    pub const fn flags(&self) -> u8 {
        self.flags
    }

    /// Raw reported member count.
    #[must_use]
    pub const fn member_count(&self) -> u32 {
        self.member_count
    }

    /// Decodes `channel:CString, flags:u8, member_count:u32`.
    ///
    /// The native `CString` destination is 128 bytes including NUL.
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
        let channel_name = read_native_cstring(reader, CHANNEL_NAME_MAX_WIRE_LEN)?;
        let flags = reader.read_u8()?;
        let member_count = reader.read_u32_le()?;
        Ok(Self {
            channel_name,
            flags,
            member_count,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native CString-capacity or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        let name_len = cstring_wire_len(
            &self.channel_name,
            "channel member-count name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        name_len.checked_add(5).ok_or(ChannelError::LengthOverflow {
            field: "channel member-count body",
        })
    }

    /// Encodes the `CString`, raw flags, and raw count.
    ///
    /// # Errors
    /// Returns native CString-capacity, allocation, or checked-size errors. No
    /// partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_cstring(&self.channel_name, &mut writer)?;
        writer.write_u8(self.flags)?;
        writer.write_u32_le(self.member_count)?;
        Ok(writer.finish())
    }
}
