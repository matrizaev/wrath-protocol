use std::collections::TryReserveError;
use std::fmt;

use super::{
    CHANNEL_NAME_MAX_WIRE_LEN, ChannelError, cstring_wire_len, read_native_cstring, write_cstring,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const MAX_NATIVE_MEMBER_COUNT: u8 = 41;
const REMOTE_MEMBER_WIRE_LEN: usize = 11;
const FIXED_BODY_LEN: usize = 44;

/// One remote voice-roster entry.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct VoiceRosterMember {
    /// Full remote-player GUID.
    pub player: Guid,
    /// Raw priority octet.
    pub priority: u8,
    /// Raw talker-priority octet.
    pub talker_priority: u8,
    /// Raw member-flags octet.
    pub flags: u8,
}

/// Voice-session roster (`SMSG_VOICE_SESSION_ROSTER_UPDATE`, opcode `0x039E`).
///
/// Its session key remains accessible through [`Self::key`] but is redacted from
/// `Debug` output.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgVoiceSessionRosterUpdate {
    session: Guid,
    network_id: u16,
    session_type: u8,
    channel_name: WireCString,
    key: [u8; 16],
    ip_address: u32,
    port: u16,
    member_count: u8,
    local_player: Guid,
    local_network_id: u8,
    local_flags: u8,
    remote_members: Vec<VoiceRosterMember>,
}

impl fmt::Debug for SmsgVoiceSessionRosterUpdate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SmsgVoiceSessionRosterUpdate")
            .field("session", &self.session)
            .field("network_id", &self.network_id)
            .field("session_type", &self.session_type)
            .field("channel_name", &self.channel_name)
            .field("key", &"[REDACTED]")
            .field("ip_address", &self.ip_address)
            .field("port", &self.port)
            .field("member_count", &self.member_count)
            .field("local_player", &self.local_player)
            .field("local_network_id", &self.local_network_id)
            .field("local_flags", &self.local_flags)
            .field("remote_members", &self.remote_members)
            .finish()
    }
}

impl SmsgVoiceSessionRosterUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x039E;

    /// Maximum total roster count safe for native's fixed 40-entry remote array.
    pub const MAX_MEMBER_COUNT: u8 = MAX_NATIVE_MEMBER_COUNT;

    /// Constructs roster while enforcing native fixed-array capacity and count relation.
    ///
    /// A raw count of zero is preserved with no remote entries; native computes
    /// signed `count - 1` and executes no loop for that case.
    ///
    /// # Errors
    /// Returns native name-capacity, count-capacity, or remote-member-count errors.
    #[expect(
        clippy::too_many_arguments,
        reason = "validated constructor mirrors independent native roster header fields"
    )]
    pub fn try_new(
        session: Guid,
        network_id: u16,
        session_type: u8,
        channel_name: WireCString,
        key: [u8; 16],
        ip_address: u32,
        port: u16,
        member_count: u8,
        local_player: Guid,
        local_network_id: u8,
        local_flags: u8,
        remote_members: Vec<VoiceRosterMember>,
    ) -> Result<Self, ChannelError> {
        validate_member_count(member_count, remote_members.len())?;
        cstring_wire_len(
            &channel_name,
            "voice roster channel name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        Ok(Self {
            session,
            network_id,
            session_type,
            channel_name,
            key,
            ip_address,
            port,
            member_count,
            local_player,
            local_network_id,
            local_flags,
            remote_members,
        })
    }

    /// Full voice-session GUID.
    pub const fn session(&self) -> Guid {
        self.session
    }

    /// Raw little-endian network/session identifier.
    #[must_use]
    pub const fn network_id(&self) -> u16 {
        self.network_id
    }

    /// Raw session-type octet.
    #[must_use]
    pub const fn session_type(&self) -> u8 {
        self.session_type
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Opaque 16-byte session key.
    #[must_use]
    pub const fn key(&self) -> &[u8; 16] {
        &self.key
    }

    /// Raw little-endian IPv4 word. Native formats its most-significant octet first.
    #[must_use]
    pub const fn ip_address(&self) -> u32 {
        self.ip_address
    }

    /// Raw little-endian voice port.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// Raw count including local player.
    #[must_use]
    pub const fn member_count(&self) -> u8 {
        self.member_count
    }

    /// Full local-player GUID.
    pub const fn local_player(&self) -> Guid {
        self.local_player
    }

    /// Local player's raw network identifier.
    #[must_use]
    pub const fn local_network_id(&self) -> u8 {
        self.local_network_id
    }

    /// Local player's raw flags.
    #[must_use]
    pub const fn local_flags(&self) -> u8 {
        self.local_flags
    }

    /// Remote roster records in wire order.
    #[must_use]
    pub fn remote_members(&self) -> &[VoiceRosterMember] {
        &self.remote_members
    }

    /// Decodes the complete fixed header followed by `member_count - 1` records.
    ///
    /// Each remote record is `guid:u64, priority:u8, talker_priority:u8,
    /// flags:u8`. Native copies the header IP/port text into an in-memory
    /// address field; that derived memory field is not present in the wire body.
    /// The native stack array holds 40 remote records, so total count is bounded
    /// to 41 before allocation. Count zero is retained with an empty remote list.
    ///
    /// # Errors
    /// Returns truncation, infeasible/oversized count, allocation, native-string,
    /// or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChannelError> {
        let session = Guid::new(reader.read_u64_le()?);
        let network_id = reader.read_u16_le()?;
        let session_type = reader.read_u8()?;
        let channel_name = read_native_cstring(reader, CHANNEL_NAME_MAX_WIRE_LEN)?;
        let key = reader.read_array::<16>()?;
        let ip_address = reader.read_u32_le()?;
        let port = reader.read_u16_le()?;
        let member_count = reader.read_u8()?;
        validate_member_count(member_count, usize::from(member_count.saturating_sub(1)))?;
        let local_player = Guid::new(reader.read_u64_le()?);
        let local_network_id = reader.read_u8()?;
        let local_flags = reader.read_u8()?;
        let remote_count = usize::from(member_count.saturating_sub(1));
        let remaining = reader.remaining()?;
        let required_bytes = remote_count.checked_mul(REMOTE_MEMBER_WIRE_LEN).ok_or(
            ChannelError::CountExceedsRemaining {
                field: "voice roster remote member",
                count: u32::from(member_count),
                required_bytes: usize::MAX,
                remaining,
            },
        )?;
        if required_bytes > remaining {
            return Err(ChannelError::CountExceedsRemaining {
                field: "voice roster remote member",
                count: u32::from(member_count),
                required_bytes,
                remaining,
            });
        }
        let mut remote_members = Vec::new();
        remote_members
            .try_reserve_exact(remote_count)
            .map_err(
                |source: TryReserveError| ChannelError::CollectionAllocation {
                    field: "voice roster remote member",
                    count: remote_count,
                    source,
                },
            )?;
        for _ in 0..remote_count {
            remote_members.push(VoiceRosterMember {
                player: Guid::new(reader.read_u64_le()?),
                priority: reader.read_u8()?,
                talker_priority: reader.read_u8()?,
                flags: reader.read_u8()?,
            });
        }
        Ok(Self {
            session,
            network_id,
            session_type,
            channel_name,
            key,
            ip_address,
            port,
            member_count,
            local_player,
            local_network_id,
            local_flags,
            remote_members,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native name-capacity, count-capacity, or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        validate_member_count(self.member_count, self.remote_members.len())?;
        let name_len = cstring_wire_len(
            &self.channel_name,
            "voice roster channel name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        let members_len = self
            .remote_members
            .len()
            .checked_mul(REMOTE_MEMBER_WIRE_LEN)
            .ok_or(ChannelError::LengthOverflow {
                field: "voice roster remote member bytes",
            })?;
        let fixed_len =
            FIXED_BODY_LEN
                .checked_add(name_len)
                .ok_or(ChannelError::LengthOverflow {
                    field: "voice roster body",
                })?;
        fixed_len
            .checked_add(members_len)
            .ok_or(ChannelError::LengthOverflow {
                field: "voice roster body",
            })
    }

    /// Encodes fields and remote members in native order.
    ///
    /// # Errors
    /// Returns native name-capacity, count relation, allocation, or checked-size
    /// errors. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.session.value())?;
        writer.write_u16_le(self.network_id)?;
        writer.write_u8(self.session_type)?;
        write_cstring(&self.channel_name, &mut writer)?;
        writer.write_bytes(&self.key)?;
        writer.write_u32_le(self.ip_address)?;
        writer.write_u16_le(self.port)?;
        writer.write_u8(self.member_count)?;
        writer.write_u64_le(self.local_player.value())?;
        writer.write_u8(self.local_network_id)?;
        writer.write_u8(self.local_flags)?;
        for member in &self.remote_members {
            writer.write_u64_le(member.player.value())?;
            writer.write_u8(member.priority)?;
            writer.write_u8(member.talker_priority)?;
            writer.write_u8(member.flags)?;
        }
        Ok(writer.finish())
    }
}

fn validate_member_count(member_count: u8, actual: usize) -> Result<(), ChannelError> {
    if member_count > MAX_NATIVE_MEMBER_COUNT {
        return Err(ChannelError::VoiceRosterCountTooLarge {
            count: member_count,
            maximum: MAX_NATIVE_MEMBER_COUNT,
        });
    }
    let expected = usize::from(member_count.saturating_sub(1));
    if actual != expected {
        return Err(ChannelError::VoiceRosterMemberCountMismatch {
            count: member_count,
            expected,
            actual,
        });
    }
    Ok(())
}
