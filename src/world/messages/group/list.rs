//! Group roster snapshot (`SMSG_GROUP_LIST`, S→C, opcode `0x007D`).

use std::collections::TryReserveError;

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::{Guid, WireCString};

const LFG_FIELDS: u8 = 0x08;
const MIN_MEMBER_WIRE_LEN: usize = 13;
const MEMBER_FIXED_LEN: usize = 12;
const LOOT_TAIL_LEN: usize = 13;

/// One other group member in wire order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GroupListMember {
    /// Raw NUL-terminated name bytes, excluding terminator.
    pub name: WireCString,
    /// Full member GUID.
    pub guid: Guid,
    /// Raw online/status octet.
    pub online_status: u8,
    /// Raw subgroup index.
    pub subgroup: u8,
    /// Raw assignment flags.
    pub assignments: u8,
    /// Raw role flags.
    pub roles: u8,
}

/// Raw loot settings appended when roster contains at least one other member.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GroupLootSettings {
    /// Raw loot-method byte.
    pub method: u8,
    /// Full master-looter GUID; native writer may send zero when not master loot.
    pub master_looter: Guid,
    /// Raw item-quality threshold.
    pub threshold: u8,
    /// Raw dungeon-difficulty byte.
    pub dungeon_difficulty: u8,
    /// Raw raid-difficulty byte.
    pub raid_difficulty: u8,
    /// Raw dynamic-difficulty byte.
    pub dynamic_difficulty: u8,
}

/// Decoded group roster with native LFG and nonempty-roster conditional tails.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGroupList {
    group_type: u8,
    subgroup: u8,
    assignments: u8,
    roles: u8,
    lfg: Option<(u8, u32)>,
    group_guid: Guid,
    sequence: u32,
    members: Vec<GroupListMember>,
    leader: Guid,
    loot: Option<GroupLootSettings>,
}

impl SmsgGroupList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x007D;

    /// Constructs a roster after validating conditional fields and count width.
    ///
    /// The LFG pair is present iff `group_type & 0x08`; loot settings are
    /// present iff at least one member record is present.
    ///
    /// # Errors
    /// Returns conditional-layout or member-count errors.
    #[expect(
        clippy::too_many_arguments,
        reason = "constructor mirrors independent fixed and conditional wire fields"
    )]
    pub fn try_new(
        group_type: u8,
        subgroup: u8,
        assignments: u8,
        roles: u8,
        lfg: Option<(u8, u32)>,
        group_guid: Guid,
        sequence: u32,
        members: Vec<GroupListMember>,
        leader: Guid,
        loot: Option<GroupLootSettings>,
    ) -> Result<Self, GroupError> {
        let lfg_selected = group_type & LFG_FIELDS != 0;
        if lfg.is_some() != lfg_selected {
            return Err(GroupError::ConditionalFieldMismatch {
                field: "group-list LFG pair",
                selector: u32::from(group_type),
            });
        }
        let member_count = Self::wire_count(members.len())?;
        let loot_selected = member_count != 0;
        if loot.is_some() != loot_selected {
            return Err(GroupError::ConditionalFieldMismatch {
                field: "group-list loot tail",
                selector: member_count,
            });
        }
        Ok(Self {
            group_type,
            subgroup,
            assignments,
            roles,
            lfg,
            group_guid,
            sequence,
            members,
            leader,
            loot,
        })
    }

    /// Returns raw group-type byte.
    #[must_use]
    pub const fn group_type(&self) -> u8 {
        self.group_type
    }
    /// Returns raw local subgroup byte.
    #[must_use]
    pub const fn subgroup(&self) -> u8 {
        self.subgroup
    }
    /// Returns raw local assignment byte.
    #[must_use]
    pub const fn assignments(&self) -> u8 {
        self.assignments
    }
    /// Returns raw local role byte.
    #[must_use]
    pub const fn roles(&self) -> u8 {
        self.roles
    }
    /// Returns optional raw LFG flags and dungeon slot.
    #[must_use]
    pub const fn lfg(&self) -> Option<(u8, u32)> {
        self.lfg
    }
    /// Returns full group GUID.
    pub const fn group_guid(&self) -> Guid {
        self.group_guid
    }
    /// Returns raw roster sequence word.
    #[must_use]
    pub const fn sequence(&self) -> u32 {
        self.sequence
    }
    /// Borrows roster members in transmitted order.
    #[must_use]
    pub fn members(&self) -> &[GroupListMember] {
        &self.members
    }
    /// Returns full leader GUID.
    pub const fn leader(&self) -> Guid {
        self.leader
    }
    /// Returns conditional loot settings.
    #[must_use]
    pub const fn loot(&self) -> Option<GroupLootSettings> {
        self.loot
    }

    /// Decodes all conditional fields, checking member feasibility before allocation.
    ///
    /// Each member requires at least one `CString` terminator, eight GUID bytes,
    /// and four status bytes. The count is also bounded by the remaining input
    /// before reserving the vector.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, allocation,
    /// count-overflow, or conditional-layout errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let group_type = reader.read_u8()?;
        let subgroup = reader.read_u8()?;
        let assignments = reader.read_u8()?;
        let roles = reader.read_u8()?;
        let lfg = if group_type & LFG_FIELDS != 0 {
            Some((reader.read_u8()?, reader.read_u32_le()?))
        } else {
            None
        };
        let group_guid = Guid::read_full(reader)?;
        let sequence = reader.read_u32_le()?;
        let count =
            usize::try_from(reader.read_u32_le()?).map_err(|_| ReadError::LengthOverflow {
                field: "group-list member count",
            })?;
        let member_bytes =
            count
                .checked_mul(MIN_MEMBER_WIRE_LEN)
                .ok_or(ReadError::LengthOverflow {
                    field: "group-list minimum member bytes",
                })?;
        let suffix_len = 8_usize
            .checked_add(if count == 0 { 0 } else { LOOT_TAIL_LEN })
            .ok_or(ReadError::LengthOverflow {
                field: "group-list required suffix",
            })?;
        let required = member_bytes
            .checked_add(suffix_len)
            .ok_or(ReadError::LengthOverflow {
                field: "group-list count and suffix",
            })?;
        reader.require_remaining(required)?;
        let mut members = Vec::new();
        members
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ReadError::Allocation { source })?;
        for _ in 0..count {
            let name = WireCString::try_from_bytes(WireCString::read_terminated_bytes(reader)?)?;
            members.push(GroupListMember {
                name,
                guid: Guid::read_full(reader)?,
                online_status: reader.read_u8()?,
                subgroup: reader.read_u8()?,
                assignments: reader.read_u8()?,
                roles: reader.read_u8()?,
            });
        }
        let leader = Guid::read_full(reader)?;
        let loot = if count != 0 {
            Some(GroupLootSettings {
                method: reader.read_u8()?,
                master_looter: Guid::read_full(reader)?,
                threshold: reader.read_u8()?,
                dungeon_difficulty: reader.read_u8()?,
                raid_difficulty: reader.read_u8()?,
                dynamic_difficulty: reader.read_u8()?,
            })
        } else {
            None
        };
        Self::try_new(
            group_type,
            subgroup,
            assignments,
            roles,
            lfg,
            group_guid,
            sequence,
            members,
            leader,
            loot,
        )
    }

    /// Returns checked body size including all `CStrings` and conditional tails.
    ///
    /// # Errors
    /// Returns member-count or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Self::wire_count(self.members.len())?;
        let mut length = 4_usize;
        if self.lfg.is_some() {
            length = add_size(length, 5, "group-list LFG fields")?;
        }
        length = add_size(length, 16, "group-list fixed prefix")?;
        for member in &self.members {
            length = add_size(
                length,
                member.name.encoded_nul_len()?,
                "group-list member name",
            )?;
            length = add_size(length, MEMBER_FIXED_LEN, "group-list member fields")?;
        }
        length = add_size(length, 8, "group-list leader GUID")?;
        if self.loot.is_some() {
            length = add_size(length, LOOT_TAIL_LEN, "group-list loot tail")?;
        }
        Ok(length)
    }

    /// Encodes roster fields in native order.
    ///
    /// # Errors
    /// Returns member-count, checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let count = Self::wire_count(self.members.len())?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.group_type)?;
        writer.write_u8(self.subgroup)?;
        writer.write_u8(self.assignments)?;
        writer.write_u8(self.roles)?;
        if let Some((lfg_flags, lfg_slot)) = self.lfg {
            writer.write_u8(lfg_flags)?;
            writer.write_u32_le(lfg_slot)?;
        }
        writer.write_u64_le(self.group_guid.value())?;
        writer.write_u32_le(self.sequence)?;
        writer.write_u32_le(count)?;
        for member in &self.members {
            member.name.write_terminated(&mut writer)?;
            writer.write_u64_le(member.guid.value())?;
            writer.write_u8(member.online_status)?;
            writer.write_u8(member.subgroup)?;
            writer.write_u8(member.assignments)?;
            writer.write_u8(member.roles)?;
        }
        writer.write_u64_le(self.leader.value())?;
        if let Some(loot) = self.loot {
            writer.write_u8(loot.method)?;
            writer.write_u64_le(loot.master_looter.value())?;
            writer.write_u8(loot.threshold)?;
            writer.write_u8(loot.dungeon_difficulty)?;
            writer.write_u8(loot.raid_difficulty)?;
            writer.write_u8(loot.dynamic_difficulty)?;
        }
        Ok(writer.finish())
    }

    fn wire_count(count: usize) -> Result<u32, GroupError> {
        u32::try_from(count).map_err(|_| GroupError::InvalidGroupMemberCount { actual: count })
    }
}

fn add_size(current: usize, amount: usize, field: &'static str) -> Result<usize, GroupError> {
    current
        .checked_add(amount)
        .ok_or(WriteError::LengthOverflow { field }.into())
}
