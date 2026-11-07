use std::convert::TryFrom;

use super::types::{GuildBankRights, GuildMemberActivity, GuildRankPermissions};
use super::wire::{
    add_length, count_u32, minimum_count_bytes, read_string, reserve_vec, string_len, write_string,
};
use super::{GUILD_BANK_TAB_COUNT, GUILD_MAX_RANKS, GuildError, GuildRoster, GuildRosterMember};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Server guild roster and rank-permission payload (`0x008A`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildRoster {
    roster: GuildRoster,
}

impl SmsgGuildRoster {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x008A;

    /// Creates a roster from validated ordered records.
    pub const fn new(roster: GuildRoster) -> Self {
        Self { roster }
    }

    /// Validated roster fields.
    #[must_use]
    pub const fn roster(&self) -> &GuildRoster {
        &self.roster
    }

    /// Decodes count-prefixed ranks and members, validating feasibility before
    /// any collection allocation. The native rank array has ten entries; each
    /// permission record is 56 bytes. Each member has a 23-byte minimum shape,
    /// plus four offline-time bytes when status is zero.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, allocation, native-bound, or
    /// checked-length errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let member_count_raw = reader.read_u32_le()?;
        let member_count =
            usize::try_from(member_count_raw).map_err(|_| GuildError::LengthOverflow {
                field: "guild roster member count",
            })?;
        let motd = read_string(reader, Some(515))?;
        let info = read_string(reader, Some(2_003))?;
        let rank_count_raw = reader.read_u32_le()?;
        let rank_count =
            usize::try_from(rank_count_raw).map_err(|_| GuildError::LengthOverflow {
                field: "guild roster rank count",
            })?;
        if rank_count > GUILD_MAX_RANKS {
            return Err(GuildError::OutOfRange {
                field: "roster rank count",
                actual: rank_count,
                maximum: GUILD_MAX_RANKS,
            });
        }
        let minimum_member_bytes =
            member_count
                .checked_mul(23)
                .ok_or(GuildError::LengthOverflow {
                    field: "guild roster minimum member region",
                })?;
        minimum_count_bytes(
            reader,
            rank_count,
            56,
            minimum_member_bytes,
            "guild roster ranks and members minimum region",
        )?;

        let mut ranks = Vec::new();
        reserve_vec(&mut ranks, rank_count)?;
        for _ in 0..rank_count {
            let rights = reader.read_u32_le()?;
            let money_per_day = reader.read_u32_le()?;
            let mut bank_tabs = [GuildBankRights::default(); GUILD_BANK_TAB_COUNT];
            for bank_tab in &mut bank_tabs {
                let tab_rights = reader.read_u32_le()?;
                let slots_per_day = reader.read_u32_le()?;
                *bank_tab = GuildBankRights {
                    rights: tab_rights,
                    slots_per_day,
                };
            }
            ranks.push(GuildRankPermissions {
                rights,
                money_per_day,
                bank_tabs,
            });
        }

        minimum_count_bytes(
            reader,
            member_count,
            23,
            0,
            "guild roster member minimum region",
        )?;
        let mut members = Vec::new();
        reserve_vec(&mut members, member_count)?;
        for _ in 0..member_count {
            let guid = Guid::new(reader.read_u64_le()?);
            let raw_status = reader.read_u8()?;
            let name = read_string(reader, Some(47))?;
            let rank = reader.read_u32_le()?;
            let level = reader.read_u8()?;
            let class = reader.read_u8()?;
            let gender = reader.read_u8()?;
            let area = reader.read_u32_le()?;
            let time_offline = if raw_status == 0 {
                Some(F32Bits::from_bits(reader.read_u32_le()?))
            } else {
                None
            };
            let public_note = read_string(reader, Some(127))?;
            let officer_note = read_string(reader, Some(127))?;
            let activity = GuildMemberActivity::try_new(raw_status, time_offline)?;
            members.push(GuildRosterMember::try_new(
                guid,
                activity,
                name,
                rank,
                level,
                class,
                gender,
                area,
                public_note,
                officer_note,
            )?);
        }
        Ok(Self::new(GuildRoster::try_new(motd, info, ranks, members)?))
    }

    /// Exact variable body length including every nested rank/member field.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for native bounds or
    /// [`GuildError::LengthOverflow`] if counts or body-size arithmetic overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        count_u32("guild roster members", self.roster.members().len())?;
        count_u32("guild roster ranks", self.roster.ranks().len())?;
        let mut length = 8_usize;
        length = add_length(
            length,
            string_len("roster MOTD", self.roster.motd(), Some(515))?,
            "SMSG_GUILD_ROSTER body",
        )?;
        length = add_length(
            length,
            string_len("roster guild info", self.roster.info(), Some(2_003))?,
            "SMSG_GUILD_ROSTER body",
        )?;
        let rank_bytes =
            self.roster
                .ranks()
                .len()
                .checked_mul(56)
                .ok_or(GuildError::LengthOverflow {
                    field: "guild roster rank bytes",
                })?;
        length = add_length(length, rank_bytes, "SMSG_GUILD_ROSTER body")?;
        for member in self.roster.members() {
            length = add_length(length, 8 + 1 + 4 + 3 + 4, "guild roster member")?;
            length = add_length(
                length,
                string_len("member name", member.name(), Some(47))?,
                "guild roster member",
            )?;
            if member.activity().time_offline().is_some() {
                length = add_length(length, 4, "guild roster offline activity")?;
            }
            length = add_length(
                length,
                string_len("member public note", member.public_note(), Some(127))?,
                "guild roster member",
            )?;
            length = add_length(
                length,
                string_len("member officer note", member.officer_note(), Some(127))?,
                "guild roster member",
            )?;
        }
        Ok(length)
    }

    /// Encodes roster counts, fixed-width rank records, and variable member
    /// records without a frame header.
    ///
    /// # Errors
    /// Returns output allocation, native-bound, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count_u32(
            "guild roster members",
            self.roster.members().len(),
        )?)?;
        write_string(&mut writer, "roster MOTD", self.roster.motd(), Some(515))?;
        write_string(
            &mut writer,
            "roster guild info",
            self.roster.info(),
            Some(2_003),
        )?;
        writer.write_u32_le(count_u32("guild roster ranks", self.roster.ranks().len())?)?;
        for rank in self.roster.ranks() {
            writer.write_u32_le(rank.rights)?;
            writer.write_u32_le(rank.money_per_day)?;
            for bank_tab in &rank.bank_tabs {
                writer.write_u32_le(bank_tab.rights)?;
                writer.write_u32_le(bank_tab.slots_per_day)?;
            }
        }
        for member in self.roster.members() {
            writer.write_u64_le(member.guid().value())?;
            writer.write_u8(member.activity().raw_status())?;
            write_string(&mut writer, "member name", member.name(), Some(47))?;
            writer.write_u32_le(member.rank())?;
            writer.write_u8(member.level())?;
            writer.write_u8(member.class())?;
            writer.write_u8(member.gender())?;
            writer.write_u32_le(member.area())?;
            if let Some(time_offline) = member.activity().time_offline() {
                writer.write_u32_le(time_offline.bits())?;
            }
            write_string(
                &mut writer,
                "member public note",
                member.public_note(),
                Some(127),
            )?;
            write_string(
                &mut writer,
                "member officer note",
                member.officer_note(),
                Some(127),
            )?;
        }
        Ok(writer.finish())
    }
}
