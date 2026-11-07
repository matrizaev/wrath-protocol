//! Lock-info, join-result, and nested lock record bodies.

use super::LfgError;
use super::server_basic::LfgRewardItem;
use super::wire::{
    check_count, check_count_with_suffix, checked_add, checked_mul, count_u8, count_u32,
    reserve_records,
};
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Dungeon lock identifier and native lock-reason value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LfgLock {
    /// Raw dungeon slot identifier.
    pub dungeon: u32,
    /// Raw lock reason.
    pub reason: u32,
}

impl LfgLock {
    fn read(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        Ok(Self {
            dungeon: reader.read_u32_le()?,
            reason: reader.read_u32_le()?,
        })
    }

    fn write(self, writer: &mut Writer) -> Result<(), LfgError> {
        writer.write_u32_le(self.dungeon)?;
        writer.write_u32_le(self.reason)?;
        Ok(())
    }
}

fn read_lock_list(
    reader: &mut Reader<'_>,
    minimum_suffix_width: usize,
) -> Result<Vec<LfgLock>, LfgError> {
    let raw_count = reader.read_u32_le()?;
    let count = usize::try_from(raw_count).map_err(|_| ReadError::LengthOverflow {
        field: "LFG lock count conversion",
    })?;
    check_count_with_suffix(reader, count, 8, minimum_suffix_width, "LFG lock count")?;
    let mut locks = Vec::new();
    reserve_records(&mut locks, count)?;
    for _ in 0..count {
        locks.push(LfgLock::read(reader)?);
    }
    Ok(locks)
}

fn write_lock_list(locks: &[LfgLock], writer: &mut Writer) -> Result<(), LfgError> {
    writer.write_u32_le(count_u32(locks.len(), "LFG lock list")?)?;
    for lock in locks {
        lock.write(writer)?;
    }
    Ok(())
}

/// Reward and lock data for one player-info dungeon.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct LfgPlayerDungeonInfo {
    /// Raw dungeon slot.
    pub dungeon: u32,
    /// Raw reward-complete byte.
    pub reward_done: u8,
    /// Raw base money bits.
    pub base_money: u32,
    /// Raw base experience.
    pub base_experience: u32,
    /// Raw variable money bits.
    pub variable_money: u32,
    /// Raw variable experience.
    pub variable_experience: u32,
    /// Reward items; count is one byte.
    pub rewards: Vec<LfgRewardItem>,
}

/// `SMSG_LFG_PLAYER_INFO` (`0x036F`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgPlayerInfo {
    /// Dungeon reward entries; count is one byte.
    pub dungeons: Vec<LfgPlayerDungeonInfo>,
    /// Player lock records; count is a `u32`.
    pub locks: Vec<LfgLock>,
}

impl SmsgLfgPlayerInfo {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x036F;

    /// Decodes one complete player lock-info body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let dungeon_count = usize::from(reader.read_u8()?);
        check_count_with_suffix(reader, dungeon_count, 22, 4, "player dungeon count")?;
        let mut dungeons = Vec::new();
        reserve_records(&mut dungeons, dungeon_count)?;
        let mut remaining_dungeons = dungeon_count;
        for _ in 0..dungeon_count {
            remaining_dungeons =
                remaining_dungeons
                    .checked_sub(1)
                    .ok_or(ReadError::LengthOverflow {
                        field: "remaining player dungeon count",
                    })?;
            let dungeon = reader.read_u32_le()?;
            let reward_done = reader.read_u8()?;
            let base_money = reader.read_u32_le()?;
            let base_experience = reader.read_u32_le()?;
            let variable_money = reader.read_u32_le()?;
            let variable_experience = reader.read_u32_le()?;
            let item_count = usize::from(reader.read_u8()?);
            let remaining_dungeon_bytes =
                remaining_dungeons
                    .checked_mul(22)
                    .ok_or(ReadError::LengthOverflow {
                        field: "remaining player dungeon bytes",
                    })?;
            let minimum_suffix_width =
                remaining_dungeon_bytes
                    .checked_add(4)
                    .ok_or(ReadError::LengthOverflow {
                        field: "player reward suffix width",
                    })?;
            check_count_with_suffix(
                reader,
                item_count,
                12,
                minimum_suffix_width,
                "player reward item count",
            )?;
            let mut rewards = Vec::new();
            reserve_records(&mut rewards, item_count)?;
            for _ in 0..item_count {
                rewards.push(LfgRewardItem::read(reader)?);
            }
            dungeons.push(LfgPlayerDungeonInfo {
                dungeon,
                reward_done,
                base_money,
                base_experience,
                variable_money,
                variable_experience,
                rewards,
            });
        }
        let locks = read_lock_list(reader, 0)?;
        Ok(Self { dungeons, locks })
    }

    /// Returns checked complete body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let _ = count_u8(self.dungeons.len(), "player dungeons")?;
        let mut length = 1_usize;
        for dungeon in &self.dungeons {
            let _ = count_u8(dungeon.rewards.len(), "player dungeon rewards")?;
            let rewards = checked_mul(dungeon.rewards.len(), 12, "player reward item bytes")?;
            length = checked_add(length, 22, "SMSG_LFG_PLAYER_INFO body")?;
            length = checked_add(length, rewards, "SMSG_LFG_PLAYER_INFO body")?;
        }
        let _ = count_u32(self.locks.len(), "player lock list")?;
        let locks = checked_mul(self.locks.len(), 8, "player lock bytes")?;
        length = checked_add(length, 4, "SMSG_LFG_PLAYER_INFO body")?;
        checked_add(length, locks, "SMSG_LFG_PLAYER_INFO body")
    }

    /// Encodes the complete player lock-info body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let dungeon_count = count_u8(self.dungeons.len(), "player dungeons")?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u8(dungeon_count)?;
        for dungeon in &self.dungeons {
            writer.write_u32_le(dungeon.dungeon)?;
            writer.write_u8(dungeon.reward_done)?;
            writer.write_u32_le(dungeon.base_money)?;
            writer.write_u32_le(dungeon.base_experience)?;
            writer.write_u32_le(dungeon.variable_money)?;
            writer.write_u32_le(dungeon.variable_experience)?;
            writer.write_u8(count_u8(dungeon.rewards.len(), "player dungeon rewards")?)?;
            for reward in &dungeon.rewards {
                (*reward).write(&mut writer)?;
            }
        }
        write_lock_list(&self.locks, &mut writer)?;
        Ok(writer.finish())
    }
}

/// Lock records associated with one party member.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct LfgPartyMemberLocks {
    /// Full raw member GUID.
    pub guid: Guid,
    /// Member's dungeon locks, with a `u32` count on wire.
    pub locks: Vec<LfgLock>,
}

fn read_party_members(
    reader: &mut Reader<'_>,
    count: usize,
) -> Result<Vec<LfgPartyMemberLocks>, LfgError> {
    check_count(reader, count, 12, "party lock member count")?;
    let mut members = Vec::new();
    reserve_records(&mut members, count)?;
    let mut remaining_members = count;
    for _ in 0..count {
        remaining_members = remaining_members
            .checked_sub(1)
            .ok_or(ReadError::LengthOverflow {
                field: "remaining party lock member count",
            })?;
        let guid = Guid::new(reader.read_u64_le()?);
        let sibling_minimum =
            remaining_members
                .checked_mul(12)
                .ok_or(ReadError::LengthOverflow {
                    field: "remaining party lock member bytes",
                })?;
        let locks = read_lock_list(reader, sibling_minimum)?;
        members.push(LfgPartyMemberLocks { guid, locks });
    }
    Ok(members)
}

fn write_party_members(
    members: &[LfgPartyMemberLocks],
    writer: &mut Writer,
) -> Result<(), LfgError> {
    for member in members {
        writer.write_u64_le(member.guid.value())?;
        write_lock_list(&member.locks, writer)?;
    }
    Ok(())
}

fn party_members_len(members: &[LfgPartyMemberLocks]) -> Result<usize, LfgError> {
    let mut length = 0_usize;
    for member in members {
        let _ = count_u32(member.locks.len(), "party member lock list")?;
        let lock_bytes = checked_mul(member.locks.len(), 8, "party member lock bytes")?;
        length = checked_add(length, 12, "party lock member bytes")?;
        length = checked_add(length, lock_bytes, "party lock member bytes")?;
    }
    Ok(length)
}

/// `SMSG_LFG_JOIN_RESULT` (`0x0364`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgJoinResult {
    /// Raw join result.
    pub result: u32,
    /// Raw result reason/state.
    pub reason: u32,
    /// Present only when native `result == 6`; count is one byte.
    pub party_members: Option<Vec<LfgPartyMemberLocks>>,
}

impl SmsgLfgJoinResult {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0364;

    /// Decodes one complete join result and its selected conditional tail.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let result = reader.read_u32_le()?;
        let reason = reader.read_u32_le()?;
        let party_members = if result == 6 {
            let count = usize::from(reader.read_u8()?);
            Some(read_party_members(reader, count)?)
        } else {
            None
        };
        Ok(Self {
            result,
            reason,
            party_members,
        })
    }

    /// Returns checked complete body width and validates the result-selected tail.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        match (self.result == 6, self.party_members.as_ref()) {
            (false, None) => Ok(8),
            (true, Some(members)) => {
                let _ = count_u8(members.len(), "party lock members")?;
                checked_add(9, party_members_len(members)?, "SMSG_LFG_JOIN_RESULT body")
            }
            _ => Err(LfgError::InvalidConditionalState {
                field: "result",
                value: u64::from(self.result),
            }),
        }
    }

    /// Encodes the complete body after validating the conditional count.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.result)?;
        writer.write_u32_le(self.reason)?;
        if let Some(members) = &self.party_members {
            writer.write_u8(count_u8(members.len(), "party lock members")?)?;
            write_party_members(members, &mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// `SMSG_LFG_PARTY_INFO` (`0x0372`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgPartyInfo {
    /// Party members; count is one byte.
    pub members: Vec<LfgPartyMemberLocks>,
}

impl SmsgLfgPartyInfo {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0372;

    /// Decodes one complete party lock-info body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let count = usize::from(reader.read_u8()?);
        let members = read_party_members(reader, count)?;
        Ok(Self { members })
    }

    /// Returns checked complete body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let _ = count_u8(self.members.len(), "party lock members")?;
        checked_add(
            1,
            party_members_len(&self.members)?,
            "SMSG_LFG_PARTY_INFO body",
        )
    }

    /// Encodes the complete party lock-info body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u8(count_u8(self.members.len(), "party lock members")?)?;
        write_party_members(&self.members, &mut writer)?;
        Ok(writer.finish())
    }
}
