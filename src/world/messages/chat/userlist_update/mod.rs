//! Channel-user update (`SMSG_USERLIST_UPDATE`, opcode `0x03F2`).

use super::{ChatError, validate_native_c_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const CHANNEL_NAME_MAX_WIRE_LEN: usize = 128;

/// Updates one channel member and channel metadata, preserving raw values.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUserlistUpdate {
    player: Guid,
    player_flags: u8,
    flags: u8,
    amount_of_players: u32,
    name: WireCString,
}

impl SmsgUserlistUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03F2;

    /// Constructs update if name fits native 128-byte capacity.
    /// Flags and count remain raw metadata.
    ///
    /// # Errors
    /// Returns [`ChatError::NativeCStringTooLong`] when encoded name exceeds
    /// native destination capacity, including its terminator.
    pub fn try_new(
        player: Guid,
        player_flags: u8,
        flags: u8,
        amount_of_players: u32,
        name: WireCString,
    ) -> Result<Self, ChatError> {
        validate_native_c_string(&name, "user-list channel name", CHANNEL_NAME_MAX_WIRE_LEN)?;
        Ok(Self {
            player,
            player_flags,
            flags,
            amount_of_players,
            name,
        })
    }

    /// Player GUID.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Raw player flags.
    #[must_use]
    pub const fn player_flags(&self) -> u8 {
        self.player_flags
    }

    /// Raw channel flags.
    #[must_use]
    pub const fn flags(&self) -> u8 {
        self.flags
    }

    /// Raw channel-member count.
    #[must_use]
    pub const fn amount_of_players(&self) -> u32 {
        self.amount_of_players
    }

    /// Channel-name bytes excluding NUL.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Decodes `guid:u64, player_flags:u8, flags:u8, count:u32, name:CString`.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        let player = Guid::new(reader.read_u64_le()?);
        let player_flags = reader.read_u8()?;
        let flags = reader.read_u8()?;
        let amount_of_players = reader.read_u32_le()?;
        let name = WireCString::try_from_bytes(
            reader.c_string_with_wire_limit(CHANNEL_NAME_MAX_WIRE_LEN)?,
        )?;
        Ok(Self {
            player,
            player_flags,
            flags,
            amount_of_players,
            name,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native-capacity or checked string-length errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChatError> {
        validate_native_c_string(
            &self.name,
            "user-list channel name",
            CHANNEL_NAME_MAX_WIRE_LEN,
        )?;
        14_usize
            .checked_add(self.name.encoded_nul_len()?)
            .ok_or(ChatError::LengthOverflow {
                field: "user-list update body",
            })
    }

    /// Encodes complete body.
    ///
    /// # Errors
    /// Returns native-capacity, allocation, or checked-size errors. No
    /// partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.player.value())?;
        writer.write_u8(self.player_flags)?;
        writer.write_u8(self.flags)?;
        writer.write_u32_le(self.amount_of_players)?;
        self.name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
