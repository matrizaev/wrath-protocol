use std::collections::TryReserveError;

use super::{
    CHANNEL_NAME_MAX_WIRE_LEN, ChannelError, checked_add_len, cstring_wire_len,
    read_native_cstring, write_cstring,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const MEMBER_WIRE_LEN: usize = 9;
const FIXED_BODY_LEN: usize = 6;

/// One channel-roster record: full GUID and raw member-flags octet.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct ChannelMember {
    /// Full member GUID.
    pub guid: Guid,
    /// Raw member-flags octet, including unknown bits.
    pub flags: u8,
}

/// Channel roster (`SMSG_CHANNEL_LIST`, opcode `0x009B`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChannelList {
    display_mode: u8,
    channel_name: WireCString,
    channel_flags: u8,
    member_count: u32,
    members: Vec<ChannelMember>,
}

impl SmsgChannelList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x009B;

    /// Constructs roster; count is derived from `members`.
    ///
    /// `display_mode` and flags remain raw octets. Native dispatch treats any
    /// nonzero display byte as display-list form.
    ///
    /// # Errors
    /// Returns native CString-capacity or u32-count overflow errors.
    pub fn try_new(
        display_mode: u8,
        channel_name: WireCString,
        channel_flags: u8,
        members: Vec<ChannelMember>,
    ) -> Result<Self, ChannelError> {
        cstring_wire_len(
            &channel_name,
            "channel-list name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        let member_count =
            u32::try_from(members.len()).map_err(|_| ChannelError::CountOutOfRange {
                field: "channel-list member",
                count: members.len(),
            })?;
        Ok(Self {
            display_mode,
            channel_name,
            channel_flags,
            member_count,
            members,
        })
    }

    /// Raw selector byte: zero selects regular list; nonzero selects display list.
    #[must_use]
    pub const fn display_mode(&self) -> u8 {
        self.display_mode
    }

    /// Channel-name bytes, excluding wire NUL.
    #[must_use]
    pub const fn channel_name(&self) -> &WireCString {
        &self.channel_name
    }

    /// Raw channel-flags octet, including unknown bits.
    #[must_use]
    pub const fn channel_flags(&self) -> u8 {
        self.channel_flags
    }

    /// Number of member records, as transmitted.
    #[must_use]
    pub const fn member_count(&self) -> u32 {
        self.member_count
    }

    /// Member records in native wire order.
    #[must_use]
    pub fn members(&self) -> &[ChannelMember] {
        &self.members
    }

    /// Decodes `display:u8, name:CString, flags:u8, count:u32, members`.
    ///
    /// Each member is `guid:u64, flags:u8`. Both native list handlers compare
    /// `count` as signed `i32` for their loops, so high-bit counts produce no
    /// member records in either display mode. The channel name is bounded by
    /// the native 128-byte destination, and count feasibility
    /// is checked before reserve.
    ///
    /// # Errors
    /// Returns truncation, count infeasibility, allocation, native-string, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChannelError> {
        let display_mode = reader.read_u8()?;
        let channel_name = read_native_cstring(reader, CHANNEL_NAME_MAX_WIRE_LEN)?;
        let channel_flags = reader.read_u8()?;
        let member_count = reader.read_u32_le()?;
        let remaining = reader.remaining()?;
        let signed_count = i32::from_le_bytes(member_count.to_le_bytes());
        let record_count = if signed_count <= 0 {
            0
        } else {
            usize::try_from(member_count).map_err(|_| ChannelError::CountExceedsRemaining {
                field: "channel-list member",
                count: member_count,
                required_bytes: usize::MAX,
                remaining,
            })?
        };
        let required_bytes = record_count.checked_mul(MEMBER_WIRE_LEN).ok_or(
            ChannelError::CountExceedsRemaining {
                field: "channel-list member",
                count: member_count,
                required_bytes: usize::MAX,
                remaining,
            },
        )?;
        if required_bytes > remaining {
            return Err(ChannelError::CountExceedsRemaining {
                field: "channel-list member",
                count: member_count,
                required_bytes,
                remaining,
            });
        }
        let mut members = Vec::new();
        members
            .try_reserve_exact(record_count)
            .map_err(
                |source: TryReserveError| ChannelError::CollectionAllocation {
                    field: "channel-list member",
                    count: record_count,
                    source,
                },
            )?;
        for _ in 0..record_count {
            let guid = Guid::new(reader.read_u64_le()?);
            let flags = reader.read_u8()?;
            members.push(ChannelMember { guid, flags });
        }
        Ok(Self {
            display_mode,
            channel_name,
            channel_flags,
            member_count,
            members,
        })
    }

    /// Returns checked complete body length.
    ///
    /// # Errors
    /// Returns native CString-capacity or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, ChannelError> {
        let name_len = cstring_wire_len(
            &self.channel_name,
            "channel-list name",
            Some(CHANNEL_NAME_MAX_WIRE_LEN),
        )?;
        let records_len = self.members.len().checked_mul(MEMBER_WIRE_LEN).ok_or(
            ChannelError::LengthOverflow {
                field: "channel-list member bytes",
            },
        )?;
        let base_len = checked_add_len(FIXED_BODY_LEN, name_len, "channel-list body")?;
        checked_add_len(base_len, records_len, "channel-list body")
    }

    /// Encodes the list selector, name, raw flags/count, and ordered members.
    ///
    /// # Errors
    /// Returns native CString-capacity, allocation, or checked-size errors. No
    /// partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.display_mode)?;
        write_cstring(&self.channel_name, &mut writer)?;
        writer.write_u8(self.channel_flags)?;
        writer.write_u32_le(self.member_count)?;
        for member in &self.members {
            writer.write_u64_le(member.guid.value())?;
            writer.write_u8(member.flags)?;
        }
        Ok(writer.finish())
    }
}
