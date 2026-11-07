//! Small server-to-client LFG message bodies and reward records.

use super::LfgError;
use super::wire::{check_count, checked_add, checked_mul, count_u8, reserve_records};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

fn empty_body(input: &[u8]) -> Result<(), LfgError> {
    Reader::new(input).finish()?;
    Ok(())
}

/// LFG reward item triple used by reward and lock-info messages.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LfgRewardItem {
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw display identifier.
    pub display_id: u32,
    /// Quantity.
    pub quantity: u32,
}

impl LfgRewardItem {
    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        Ok(Self {
            item_id: reader.read_u32_le()?,
            display_id: reader.read_u32_le()?,
            quantity: reader.read_u32_le()?,
        })
    }

    pub(super) fn write(self, writer: &mut Writer) -> Result<(), LfgError> {
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.display_id)?;
        writer.write_u32_le(self.quantity)?;
        Ok(())
    }
}

/// `SMSG_LFG_PLAYER_REWARD` completion reward (`0x01FF`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgPlayerReward {
    /// Raw random dungeon slot.
    pub random_slot: u32,
    /// Raw completed dungeon slot.
    pub actual_slot: u32,
    /// Raw first-completion byte.
    pub done: u8,
    /// Raw stranger count.
    pub strangers: u32,
    /// Raw base money bits.
    pub base_money: u32,
    /// Raw base experience.
    pub base_experience: u32,
    /// Raw variable money bits.
    pub variable_money: u32,
    /// Raw variable experience.
    pub variable_experience: u32,
    /// Reward item records; wire count is `u8`.
    pub rewards: Vec<LfgRewardItem>,
}

impl SmsgLfgPlayerReward {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x01FF;

    /// Decodes one complete reward body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let random_slot = reader.read_u32_le()?;
        let actual_slot = reader.read_u32_le()?;
        let done = reader.read_u8()?;
        let strangers = reader.read_u32_le()?;
        let base_money = reader.read_u32_le()?;
        let base_experience = reader.read_u32_le()?;
        let variable_money = reader.read_u32_le()?;
        let variable_experience = reader.read_u32_le()?;
        let count = usize::from(reader.read_u8()?);
        check_count(reader, count, 12, "reward item count")?;
        let mut rewards = Vec::new();
        reserve_records(&mut rewards, count)?;
        for _ in 0..count {
            rewards.push(LfgRewardItem::read(reader)?);
        }
        Ok(Self {
            random_slot,
            actual_slot,
            done,
            strangers,
            base_money,
            base_experience,
            variable_money,
            variable_experience,
            rewards,
        })
    }

    /// Returns checked complete body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let _ = count_u8(self.rewards.len(), "reward items")?;
        let records = checked_mul(self.rewards.len(), 12, "reward item bytes")?;
        checked_add(30, records, "SMSG_LFG_PLAYER_REWARD body")
    }

    /// Encodes the complete reward body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let count = count_u8(self.rewards.len(), "reward items")?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.random_slot)?;
        writer.write_u32_le(self.actual_slot)?;
        writer.write_u8(self.done)?;
        writer.write_u32_le(self.strangers)?;
        writer.write_u32_le(self.base_money)?;
        writer.write_u32_le(self.base_experience)?;
        writer.write_u32_le(self.variable_money)?;
        writer.write_u32_le(self.variable_experience)?;
        writer.write_u8(count)?;
        for reward in &self.rewards {
            (*reward).write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// `SMSG_LFG_OFFER_CONTINUE` dungeon offer (`0x0293`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLfgOfferContinue {
    /// Raw dungeon slot value.
    pub dungeon_entry: u32,
}

impl SmsgLfgOfferContinue {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0293;

    /// Decodes one complete four-byte body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        Ok(Self {
            dungeon_entry: reader.read_u32_le()?,
        })
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.dungeon_entry)?;
        Ok(writer.finish())
    }
}

/// `SMSG_LFG_ROLE_CHOSEN` role-check response (`0x02BB`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLfgRoleChosen {
    /// Full raw player GUID.
    pub guid: Guid,
    /// Raw ready/accepted byte.
    pub ready: u8,
    /// Raw role mask.
    pub roles: u32,
}

impl SmsgLfgRoleChosen {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x02BB;

    /// Decodes one complete 13-byte body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        Ok(Self {
            guid: Guid::new(reader.read_u64_le()?),
            ready: reader.read_u8()?,
            roles: reader.read_u32_le()?,
        })
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        13
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(13)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.ready)?;
        writer.write_u32_le(self.roles)?;
        Ok(writer.finish())
    }
}

/// `SMSG_LFG_UPDATE_SEARCH` search-queue state (`0x0369`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLfgUpdateSearch {
    /// Raw joined/status byte.
    pub joined: u8,
}

impl SmsgLfgUpdateSearch {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0369;

    /// Decodes one complete byte.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        Ok(Self {
            joined: reader.read_u8()?,
        })
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        1
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.joined)?;
        Ok(writer.finish())
    }
}

/// Empty active-handler `SMSG_LFG_DISABLED` state reset (`0x0398`, S→C).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLfgDisabled;

impl SmsgLfgDisabled {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0398;

    /// Decodes an empty complete body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        empty_body(input)?;
        Ok(Self)
    }

    pub(crate) const fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes an empty body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}
