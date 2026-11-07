//! Proposal, role-check, and vote message bodies.

use super::LfgError;
use super::wire::{
    check_count, check_string_width, checked_add, checked_mul, count_u8, read_string,
    reserve_records, write_string,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const MAX_COMMENT_WIRE_LEN: usize = 256;
const MAX_NATIVE_PROPOSAL_MEMBERS: usize = 5;

/// One native proposal participant's role and response flags.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LfgProposalMember {
    /// Raw role mask.
    pub roles: u32,
    /// Raw current-player byte.
    pub is_current_player: u8,
    /// Raw in-dungeon byte.
    pub in_dungeon: u8,
    /// Raw same-group byte.
    pub in_same_group: u8,
    /// Raw answered byte.
    pub answered: u8,
    /// Raw accepted byte.
    pub accepted: u8,
}

/// `SMSG_LFG_PROPOSAL_UPDATE` (`0x0361`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgProposalUpdate {
    /// Raw dungeon slot.
    pub dungeon_id: u32,
    /// Raw proposal state.
    pub state: u8,
    /// Raw proposal identifier.
    pub proposal_id: u32,
    /// Raw encounter completion mask.
    pub encounters_finished: u32,
    /// Raw silent byte.
    pub silent: u8,
    /// The one-byte count selects at most five native storage entries; larger counts are unsupported.
    pub members: Vec<LfgProposalMember>,
}

impl SmsgLfgProposalUpdate {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0361;

    /// Decodes one complete proposal update.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let dungeon_id = reader.read_u32_le()?;
        let state = reader.read_u8()?;
        let proposal_id = reader.read_u32_le()?;
        let encounters_finished = reader.read_u32_le()?;
        let silent = reader.read_u8()?;
        let raw_count = reader.read_u8()?;
        let count = usize::from(raw_count);
        if count > MAX_NATIVE_PROPOSAL_MEMBERS {
            return Err(LfgError::UnsupportedLayout {
                field: "proposal member count",
                value: u64::from(raw_count),
            });
        }
        check_count(reader, count, 9, "proposal member count")?;
        let mut members = Vec::new();
        reserve_records(&mut members, count)?;
        for _ in 0..count {
            members.push(LfgProposalMember {
                roles: reader.read_u32_le()?,
                is_current_player: reader.read_u8()?,
                in_dungeon: reader.read_u8()?,
                in_same_group: reader.read_u8()?,
                answered: reader.read_u8()?,
                accepted: reader.read_u8()?,
            });
        }
        Ok(Self {
            dungeon_id,
            state,
            proposal_id,
            encounters_finished,
            silent,
            members,
        })
    }

    /// Returns checked body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let count = count_u8(self.members.len(), "proposal members")?;
        if usize::from(count) > MAX_NATIVE_PROPOSAL_MEMBERS {
            return Err(LfgError::UnsupportedLayout {
                field: "proposal member count",
                value: u64::from(count),
            });
        }
        let records = checked_mul(self.members.len(), 9, "proposal member bytes")?;
        checked_add(15, records, "SMSG_LFG_PROPOSAL_UPDATE body")
    }

    /// Encodes the complete proposal update.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let count = count_u8(self.members.len(), "proposal members")?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.dungeon_id)?;
        writer.write_u8(self.state)?;
        writer.write_u32_le(self.proposal_id)?;
        writer.write_u32_le(self.encounters_finished)?;
        writer.write_u8(self.silent)?;
        writer.write_u8(count)?;
        for member in &self.members {
            writer.write_u32_le(member.roles)?;
            writer.write_u8(member.is_current_player)?;
            writer.write_u8(member.in_dungeon)?;
            writer.write_u8(member.in_same_group)?;
            writer.write_u8(member.answered)?;
            writer.write_u8(member.accepted)?;
        }
        Ok(writer.finish())
    }
}

/// One participant's role-check record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LfgRoleCheckMember {
    /// Full raw player GUID.
    pub guid: Guid,
    /// Raw confirmed byte.
    pub confirmed: u8,
    /// Raw role mask.
    pub roles: u32,
    /// Raw character level byte.
    pub level: u8,
}

/// `SMSG_LFG_ROLE_CHECK_UPDATE` (`0x0363`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgRoleCheckUpdate {
    /// Raw role-check state.
    pub state: u32,
    /// Raw beginning byte.
    pub beginning: u8,
    /// Dungeon slot identifiers; count is one byte.
    pub slots: Vec<u32>,
    /// Role-check participants; count is one byte.
    pub members: Vec<LfgRoleCheckMember>,
}

impl SmsgLfgRoleCheckUpdate {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0363;

    /// Decodes one complete role-check update.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let state = reader.read_u32_le()?;
        let beginning = reader.read_u8()?;
        let slot_count = usize::from(reader.read_u8()?);
        let slots = reader.read_u32_vec(slot_count, 1)?;
        let member_count = usize::from(reader.read_u8()?);
        check_count(reader, member_count, 14, "role-check member count")?;
        let mut members = Vec::new();
        reserve_records(&mut members, member_count)?;
        for _ in 0..member_count {
            members.push(LfgRoleCheckMember {
                guid: Guid::new(reader.read_u64_le()?),
                confirmed: reader.read_u8()?,
                roles: reader.read_u32_le()?,
                level: reader.read_u8()?,
            });
        }
        Ok(Self {
            state,
            beginning,
            slots,
            members,
        })
    }

    /// Returns checked body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let _ = count_u8(self.slots.len(), "role-check slots")?;
        let _ = count_u8(self.members.len(), "role-check members")?;
        let slots = checked_mul(self.slots.len(), 4, "role-check slot bytes")?;
        let members = checked_mul(self.members.len(), 14, "role-check member bytes")?;
        let mut length = 6_usize;
        length = checked_add(length, slots, "SMSG_LFG_ROLE_CHECK_UPDATE body")?;
        length = checked_add(length, 1, "SMSG_LFG_ROLE_CHECK_UPDATE body")?;
        checked_add(length, members, "SMSG_LFG_ROLE_CHECK_UPDATE body")
    }

    /// Encodes the complete role-check update.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let slot_count = count_u8(self.slots.len(), "role-check slots")?;
        let member_count = count_u8(self.members.len(), "role-check members")?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.state)?;
        writer.write_u8(self.beginning)?;
        writer.write_u8(slot_count)?;
        for slot in &self.slots {
            writer.write_u32_le(*slot)?;
        }
        writer.write_u8(member_count)?;
        for member in &self.members {
            writer.write_u64_le(member.guid.value())?;
            writer.write_u8(member.confirmed)?;
            writer.write_u32_le(member.roles)?;
            writer.write_u8(member.level)?;
        }
        Ok(writer.finish())
    }
}

/// `SMSG_LFG_BOOT_PROPOSAL_UPDATE` (`0x036D`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgBootProposalUpdate {
    /// Raw vote-in-progress byte.
    pub in_progress: u8,
    /// Raw did-vote byte.
    pub did_vote: u8,
    /// Raw local-vote byte.
    pub my_vote: u8,
    /// Full raw target GUID.
    pub target: Guid,
    /// Raw total vote count.
    pub total_votes: u32,
    /// Raw agree vote count.
    pub agree_votes: u32,
    /// Raw remaining time value.
    pub time_left: u32,
    /// Raw votes-needed value.
    pub votes_needed: u32,
    /// Raw reason bytes excluding the wire NUL.
    pub reason: WireCString,
}

impl SmsgLfgBootProposalUpdate {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x036D;

    /// Decodes one complete boot proposal body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let in_progress = reader.read_u8()?;
        let did_vote = reader.read_u8()?;
        let my_vote = reader.read_u8()?;
        let target = Guid::new(reader.read_u64_le()?);
        let total_votes = reader.read_u32_le()?;
        let agree_votes = reader.read_u32_le()?;
        let time_left = reader.read_u32_le()?;
        let votes_needed = reader.read_u32_le()?;
        let reason = read_string(reader, MAX_COMMENT_WIRE_LEN, 0)?;
        Ok(Self {
            in_progress,
            did_vote,
            my_vote,
            target,
            total_votes,
            agree_votes,
            time_left,
            votes_needed,
            reason,
        })
    }

    /// Returns checked complete body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let reason = check_string_width(&self.reason, MAX_COMMENT_WIRE_LEN, "boot reason")?;
        checked_add(27, reason, "SMSG_LFG_BOOT_PROPOSAL_UPDATE body")
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u8(self.in_progress)?;
        writer.write_u8(self.did_vote)?;
        writer.write_u8(self.my_vote)?;
        writer.write_u64_le(self.target.value())?;
        writer.write_u32_le(self.total_votes)?;
        writer.write_u32_le(self.agree_votes)?;
        writer.write_u32_le(self.time_left)?;
        writer.write_u32_le(self.votes_needed)?;
        write_string(&mut writer, &self.reason)?;
        Ok(writer.finish())
    }
}
