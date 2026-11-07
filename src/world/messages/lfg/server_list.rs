//! Native-conditional `SMSG_UPDATE_LFG_LIST` records and body codec.

use super::LfgError;
use super::wire::{
    check_count, check_count_with_suffix, check_string_width, checked_add, checked_mul, count_u32,
    read_string, reserve_records, write_string,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, WireCString};

const MAX_COMMENT_WIRE_LEN: usize = 256;
const GROUP_COMMENT: u32 = 0x02;
const GROUP_ROLES: u32 = 0x10;
const GROUP_BOUND: u32 = 0x80;
const PLAYER_CHARACTER_INFO: u32 = 0x01;
const PLAYER_COMMENT: u32 = 0x02;
const PLAYER_LEADER: u32 = 0x04;
const PLAYER_GROUP_GUID: u32 = 0x08;
const PLAYER_ROLES: u32 = 0x10;
const PLAYER_AREA: u32 = 0x20;
const PLAYER_STATUS: u32 = 0x40;
const PLAYER_BOUND: u32 = 0x80;

/// Character-stat fields selected by `LFG_UPDATE_FLAG_CHARACTERINFO`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub struct LfgListCharacterInfo {
    /// Raw level byte.
    pub level: u8,
    /// Raw class byte.
    pub class: u8,
    /// Raw race byte.
    pub race: u8,
    /// Three talent-tree bytes.
    pub talents: [u8; 3],
    /// Armor.
    pub armor: u32,
    /// Spell damage.
    pub spell_damage: u32,
    /// Spell healing.
    pub spell_heal: u32,
    /// Melee critical rating.
    pub crit_melee: u32,
    /// Ranged critical rating.
    pub crit_ranged: u32,
    /// Spell critical rating.
    pub crit_spell: u32,
    /// Mana regeneration per five seconds.
    pub mp5: F32Bits,
    /// Combat mana regeneration per five seconds.
    pub mp5_combat: F32Bits,
    /// Attack power.
    pub attack_power: u32,
    /// Agility.
    pub agility: u32,
    /// Maximum health.
    pub max_health: u32,
    /// Maximum mana.
    pub max_mana: u32,
    /// Raw online marker stored in native `talentpoints` field.
    pub online: u32,
    /// Average item level as native IEEE-754 binary32.
    pub average_item_level: F32Bits,
    /// Defense skill.
    pub defense_skill: u32,
    /// Dodge rating.
    pub dodge_rating: u32,
    /// Block rating.
    pub block_rating: u32,
    /// Parry rating.
    pub parry_rating: u32,
    /// Haste rating.
    pub haste_rating: u32,
    /// Expertise rating.
    pub expertise_rating: u32,
}

impl LfgListCharacterInfo {
    fn read(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        Ok(Self {
            level: reader.read_u8()?,
            class: reader.read_u8()?,
            race: reader.read_u8()?,
            talents: reader.read_array::<3>()?,
            armor: reader.read_u32_le()?,
            spell_damage: reader.read_u32_le()?,
            spell_heal: reader.read_u32_le()?,
            crit_melee: reader.read_u32_le()?,
            crit_ranged: reader.read_u32_le()?,
            crit_spell: reader.read_u32_le()?,
            mp5: F32Bits::from_bits(reader.read_u32_le()?),
            mp5_combat: F32Bits::from_bits(reader.read_u32_le()?),
            attack_power: reader.read_u32_le()?,
            agility: reader.read_u32_le()?,
            max_health: reader.read_u32_le()?,
            max_mana: reader.read_u32_le()?,
            online: reader.read_u32_le()?,
            average_item_level: F32Bits::from_bits(reader.read_u32_le()?),
            defense_skill: reader.read_u32_le()?,
            dodge_rating: reader.read_u32_le()?,
            block_rating: reader.read_u32_le()?,
            parry_rating: reader.read_u32_le()?,
            haste_rating: reader.read_u32_le()?,
            expertise_rating: reader.read_u32_le()?,
        })
    }

    fn write(self, writer: &mut Writer) -> Result<(), LfgError> {
        writer.write_u8(self.level)?;
        writer.write_u8(self.class)?;
        writer.write_u8(self.race)?;
        writer.write_bytes(&self.talents)?;
        writer.write_u32_le(self.armor)?;
        writer.write_u32_le(self.spell_damage)?;
        writer.write_u32_le(self.spell_heal)?;
        writer.write_u32_le(self.crit_melee)?;
        writer.write_u32_le(self.crit_ranged)?;
        writer.write_u32_le(self.crit_spell)?;
        writer.write_u32_le(self.mp5.bits())?;
        writer.write_u32_le(self.mp5_combat.bits())?;
        writer.write_u32_le(self.attack_power)?;
        writer.write_u32_le(self.agility)?;
        writer.write_u32_le(self.max_health)?;
        writer.write_u32_le(self.max_mana)?;
        writer.write_u32_le(self.online)?;
        writer.write_u32_le(self.average_item_level.bits())?;
        writer.write_u32_le(self.defense_skill)?;
        writer.write_u32_le(self.dodge_rating)?;
        writer.write_u32_le(self.block_rating)?;
        writer.write_u32_le(self.parry_rating)?;
        writer.write_u32_le(self.haste_rating)?;
        writer.write_u32_le(self.expertise_rating)?;
        Ok(())
    }
}

/// Conditional group record in an LFG search-list update.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct LfgListGroup {
    /// Full raw group GUID.
    pub guid: Guid,
    /// Raw selector bitmask; unrecognized bits are preserved.
    pub flags: u32,
    /// Present when flag `0x02` is set.
    pub comment: Option<WireCString>,
    /// Present when flag `0x10` is set.
    pub roles: Option<[u8; 3]>,
    /// Present with `encounter_mask` when flag `0x80` is set.
    pub instance_guid: Option<Guid>,
    /// Present with `instance_guid` when flag `0x80` is set.
    pub encounter_mask: Option<u32>,
}

impl LfgListGroup {
    fn read(reader: &mut Reader<'_>, minimum_following_bytes: usize) -> Result<Self, LfgError> {
        let guid = Guid::new(reader.read_u64_le()?);
        let flags = reader.read_u32_le()?;
        let mut suffix = minimum_following_bytes;
        if flags & GROUP_ROLES != 0 {
            suffix = checked_add(suffix, 3, "group roles suffix")?;
        }
        if flags & GROUP_BOUND != 0 {
            suffix = checked_add(suffix, 12, "group bound suffix")?;
        }
        let comment = if flags & GROUP_COMMENT != 0 {
            Some(read_string(reader, MAX_COMMENT_WIRE_LEN, suffix)?)
        } else {
            None
        };
        let roles = if flags & GROUP_ROLES != 0 {
            Some(reader.read_array::<3>()?)
        } else {
            None
        };
        let (instance_guid, encounter_mask) = if flags & GROUP_BOUND != 0 {
            (
                Some(Guid::new(reader.read_u64_le()?)),
                Some(reader.read_u32_le()?),
            )
        } else {
            (None, None)
        };
        Ok(Self {
            guid,
            flags,
            comment,
            roles,
            instance_guid,
            encounter_mask,
        })
    }

    fn validate(&self) -> Result<usize, LfgError> {
        let comment_width = selected_string_width(
            self.flags & GROUP_COMMENT != 0,
            self.comment.as_ref(),
            "group comment",
        )?;
        validate_selected(
            self.flags & GROUP_ROLES != 0,
            self.roles.is_some(),
            "group roles",
            self.flags,
        )?;
        validate_selected(
            self.flags & GROUP_BOUND != 0,
            self.instance_guid.is_some() && self.encounter_mask.is_some(),
            "group bound fields",
            self.flags,
        )?;
        validate_selected(
            self.flags & GROUP_BOUND == 0,
            self.instance_guid.is_none() && self.encounter_mask.is_none(),
            "group bound fields",
            self.flags,
        )?;
        let mut length = 12_usize;
        if let Some(width) = comment_width {
            length = checked_add(length, width, "LFG list group")?;
        }
        if self.roles.is_some() {
            length = checked_add(length, 3, "LFG list group")?;
        }
        if self.instance_guid.is_some() {
            length = checked_add(length, 12, "LFG list group")?;
        }
        Ok(length)
    }

    fn write(&self, writer: &mut Writer) -> Result<(), LfgError> {
        self.validate()?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.flags)?;
        if let Some(comment) = &self.comment {
            write_string(writer, comment)?;
        }
        if let Some(roles) = self.roles {
            writer.write_bytes(&roles)?;
        }
        if let Some(instance) = self.instance_guid {
            writer.write_u64_le(instance.value())?;
            if let Some(mask) = self.encounter_mask {
                writer.write_u32_le(mask)?;
            }
        }
        Ok(())
    }
}

/// Conditional player record in an LFG search-list update.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct LfgListPlayer {
    /// Full raw player GUID.
    pub guid: Guid,
    /// Raw selector bitmask; unrecognized bits are preserved.
    pub flags: u32,
    /// Present when flag `0x01` is set.
    pub character_info: Option<LfgListCharacterInfo>,
    /// Present when flag `0x02` is set.
    pub comment: Option<WireCString>,
    /// Present when flag `0x04` is set.
    pub leader: Option<u8>,
    /// Present when flag `0x08` is set.
    pub group_guid: Option<Guid>,
    /// Present when flag `0x10` is set.
    pub roles: Option<u8>,
    /// Present when flag `0x20` is set.
    pub area: Option<u32>,
    /// Present when flag `0x40` is set.
    pub status: Option<u8>,
    /// Present with `encounter_mask` when flag `0x80` is set.
    pub instance_guid: Option<Guid>,
    /// Present with `instance_guid` when flag `0x80` is set.
    pub encounter_mask: Option<u32>,
}

impl LfgListPlayer {
    fn suffix_width(flags: u32) -> Result<usize, LfgError> {
        let mut width = 0_usize;
        for (flag, field_width) in [
            (PLAYER_LEADER, 1_usize),
            (PLAYER_GROUP_GUID, 8),
            (PLAYER_ROLES, 1),
            (PLAYER_AREA, 4),
            (PLAYER_STATUS, 1),
            (PLAYER_BOUND, 12),
        ] {
            if flags & flag != 0 {
                width = checked_add(width, field_width, "player comment suffix")?;
            }
        }
        Ok(width)
    }

    fn read(reader: &mut Reader<'_>, minimum_following_bytes: usize) -> Result<Self, LfgError> {
        let guid = Guid::new(reader.read_u64_le()?);
        let flags = reader.read_u32_le()?;
        let character_info = if flags & PLAYER_CHARACTER_INFO != 0 {
            Some(LfgListCharacterInfo::read(reader)?)
        } else {
            None
        };
        let comment = if flags & PLAYER_COMMENT != 0 {
            let minimum_remaining = checked_add(
                Self::suffix_width(flags)?,
                minimum_following_bytes,
                "player comment suffix",
            )?;
            Some(read_string(
                reader,
                MAX_COMMENT_WIRE_LEN,
                minimum_remaining,
            )?)
        } else {
            None
        };
        let leader = if flags & PLAYER_LEADER != 0 {
            Some(reader.read_u8()?)
        } else {
            None
        };
        let group_guid = if flags & PLAYER_GROUP_GUID != 0 {
            Some(Guid::new(reader.read_u64_le()?))
        } else {
            None
        };
        let roles = if flags & PLAYER_ROLES != 0 {
            Some(reader.read_u8()?)
        } else {
            None
        };
        let area = if flags & PLAYER_AREA != 0 {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        let status = if flags & PLAYER_STATUS != 0 {
            Some(reader.read_u8()?)
        } else {
            None
        };
        let (instance_guid, encounter_mask) = if flags & PLAYER_BOUND != 0 {
            (
                Some(Guid::new(reader.read_u64_le()?)),
                Some(reader.read_u32_le()?),
            )
        } else {
            (None, None)
        };
        Ok(Self {
            guid,
            flags,
            character_info,
            comment,
            leader,
            group_guid,
            roles,
            area,
            status,
            instance_guid,
            encounter_mask,
        })
    }

    fn validate(&self) -> Result<usize, LfgError> {
        validate_selected(
            self.flags & PLAYER_CHARACTER_INFO != 0,
            self.character_info.is_some(),
            "player character info",
            self.flags,
        )?;
        let comment_width = selected_string_width(
            self.flags & PLAYER_COMMENT != 0,
            self.comment.as_ref(),
            "player comment",
        )?;
        validate_selected(
            self.flags & PLAYER_LEADER != 0,
            self.leader.is_some(),
            "player leader byte",
            self.flags,
        )?;
        validate_selected(
            self.flags & PLAYER_GROUP_GUID != 0,
            self.group_guid.is_some(),
            "player group GUID",
            self.flags,
        )?;
        validate_selected(
            self.flags & PLAYER_ROLES != 0,
            self.roles.is_some(),
            "player roles byte",
            self.flags,
        )?;
        validate_selected(
            self.flags & PLAYER_AREA != 0,
            self.area.is_some(),
            "player area",
            self.flags,
        )?;
        validate_selected(
            self.flags & PLAYER_STATUS != 0,
            self.status.is_some(),
            "player status byte",
            self.flags,
        )?;
        validate_selected(
            self.flags & PLAYER_BOUND != 0,
            self.instance_guid.is_some() && self.encounter_mask.is_some(),
            "player bound fields",
            self.flags,
        )?;
        validate_selected(
            self.flags & PLAYER_BOUND == 0,
            self.instance_guid.is_none() && self.encounter_mask.is_none(),
            "player bound fields",
            self.flags,
        )?;

        let mut length = 12_usize;
        if self.character_info.is_some() {
            length = checked_add(length, 86, "LFG list player")?;
        }
        if let Some(width) = comment_width {
            length = checked_add(length, width, "LFG list player")?;
        }
        if self.leader.is_some() {
            length = checked_add(length, 1, "LFG list player")?;
        }
        if self.group_guid.is_some() {
            length = checked_add(length, 8, "LFG list player")?;
        }
        if self.roles.is_some() {
            length = checked_add(length, 1, "LFG list player")?;
        }
        if self.area.is_some() {
            length = checked_add(length, 4, "LFG list player")?;
        }
        if self.status.is_some() {
            length = checked_add(length, 1, "LFG list player")?;
        }
        if self.instance_guid.is_some() {
            length = checked_add(length, 12, "LFG list player")?;
        }
        Ok(length)
    }

    fn write(&self, writer: &mut Writer) -> Result<(), LfgError> {
        self.validate()?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.flags)?;
        if let Some(character) = self.character_info {
            character.write(writer)?;
        }
        if let Some(comment) = &self.comment {
            write_string(writer, comment)?;
        }
        if let Some(leader) = self.leader {
            writer.write_u8(leader)?;
        }
        if let Some(group) = self.group_guid {
            writer.write_u64_le(group.value())?;
        }
        if let Some(roles) = self.roles {
            writer.write_u8(roles)?;
        }
        if let Some(area) = self.area {
            writer.write_u32_le(area)?;
        }
        if let Some(status) = self.status {
            writer.write_u8(status)?;
        }
        if let Some(instance) = self.instance_guid {
            writer.write_u64_le(instance.value())?;
            if let Some(mask) = self.encounter_mask {
                writer.write_u32_le(mask)?;
            }
        }
        Ok(())
    }
}

fn validate_selected(
    selected: bool,
    present: bool,
    field: &'static str,
    flags: u32,
) -> Result<(), LfgError> {
    if selected == present {
        Ok(())
    } else {
        Err(LfgError::InvalidConditionalState {
            field,
            value: u64::from(flags),
        })
    }
}

fn selected_string_width(
    selected: bool,
    value: Option<&WireCString>,
    field: &'static str,
) -> Result<Option<usize>, LfgError> {
    match (selected, value) {
        (false, None) => Ok(None),
        (true, Some(value)) => Ok(Some(check_string_width(
            value,
            MAX_COMMENT_WIRE_LEN,
            field,
        )?)),
        _ => Err(LfgError::InvalidConditionalState {
            field,
            value: u64::from(u8::from(selected)),
        }),
    }
}

/// `SMSG_UPDATE_LFG_LIST` (`0x0360`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgUpdateLfgList {
    /// Raw LFG type value.
    pub lfg_type: u32,
    /// Raw dungeon identifier.
    pub dungeon_id: u32,
    /// Raw update selector: zero is full; any nonzero value carries deletions.
    pub update_type: u8,
    /// Deleted GUIDs selected by nonzero `update_type`; count is `u32`.
    pub deleted_guids: Vec<Guid>,
    /// Native unknown/reserved group-count-adjacent dword.
    pub group_unknown: u32,
    /// Group records; count is `u32`.
    pub groups: Vec<LfgListGroup>,
    /// Native unknown/reserved player-count-adjacent dword.
    pub player_unknown: u32,
    /// Player records; count is `u32`.
    pub players: Vec<LfgListPlayer>,
}

impl SmsgUpdateLfgList {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0360;

    /// Decodes one complete update with native nonzero-incremental selector semantics.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let lfg_type = reader.read_u32_le()?;
        let dungeon_id = reader.read_u32_le()?;
        let update_type = reader.read_u8()?;
        let deleted_guids = if update_type != 0 {
            let count_raw = reader.read_u32_le()?;
            let count = usize::try_from(count_raw).map_err(|_| {
                crate::codec::ReadError::LengthOverflow {
                    field: "deleted GUID count conversion",
                }
            })?;
            check_count_with_suffix(reader, count, 8, 16, "deleted GUID count")?;
            let mut guids = Vec::new();
            reserve_records(&mut guids, count)?;
            for _ in 0..count {
                guids.push(Guid::new(reader.read_u64_le()?));
            }
            guids
        } else {
            Vec::new()
        };
        let group_count_raw = reader.read_u32_le()?;
        let group_count = usize::try_from(group_count_raw).map_err(|_| {
            crate::codec::ReadError::LengthOverflow {
                field: "LFG group count conversion",
            }
        })?;
        let group_unknown = reader.read_u32_le()?;
        check_count_with_suffix(reader, group_count, 12, 8, "LFG group count")?;
        let mut groups = Vec::new();
        reserve_records(&mut groups, group_count)?;
        let mut remaining_groups = group_count;
        for _ in 0..group_count {
            remaining_groups =
                remaining_groups
                    .checked_sub(1)
                    .ok_or(crate::codec::ReadError::LengthOverflow {
                        field: "remaining LFG groups",
                    })?;
            let following_group_bytes = remaining_groups.checked_mul(12).ok_or(
                crate::codec::ReadError::LengthOverflow {
                    field: "remaining LFG group bytes",
                },
            )?;
            let minimum_following_bytes = following_group_bytes.checked_add(8).ok_or(
                crate::codec::ReadError::LengthOverflow {
                    field: "LFG group suffix bytes",
                },
            )?;
            groups.push(LfgListGroup::read(reader, minimum_following_bytes)?);
        }
        let player_count_raw = reader.read_u32_le()?;
        let player_count = usize::try_from(player_count_raw).map_err(|_| {
            crate::codec::ReadError::LengthOverflow {
                field: "LFG player count conversion",
            }
        })?;
        let player_unknown = reader.read_u32_le()?;
        check_count(reader, player_count, 12, "LFG player count")?;
        let mut players = Vec::new();
        reserve_records(&mut players, player_count)?;
        let mut remaining_players = player_count;
        for _ in 0..player_count {
            remaining_players = remaining_players.checked_sub(1).ok_or(
                crate::codec::ReadError::LengthOverflow {
                    field: "remaining LFG players",
                },
            )?;
            let minimum_following_bytes = remaining_players.checked_mul(12).ok_or(
                crate::codec::ReadError::LengthOverflow {
                    field: "remaining LFG player bytes",
                },
            )?;
            players.push(LfgListPlayer::read(reader, minimum_following_bytes)?);
        }
        Ok(Self {
            lfg_type,
            dungeon_id,
            update_type,
            deleted_guids,
            group_unknown,
            groups,
            player_unknown,
            players,
        })
    }

    /// Returns checked body width and validates all selector/count contracts.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let _ = count_u32(self.groups.len(), "LFG groups")?;
        let _ = count_u32(self.players.len(), "LFG players")?;
        let mut length = 25_usize;
        if self.update_type == 0 {
            if !self.deleted_guids.is_empty() {
                return Err(LfgError::InvalidConditionalState {
                    field: "update_type/deleted_guids",
                    value: 0,
                });
            }
        } else {
            let _ = count_u32(self.deleted_guids.len(), "deleted GUIDs")?;
            let deleted = checked_mul(self.deleted_guids.len(), 8, "deleted GUID bytes")?;
            length = checked_add(length, 4, "SMSG_UPDATE_LFG_LIST body")?;
            length = checked_add(length, deleted, "SMSG_UPDATE_LFG_LIST body")?;
        }
        for group in &self.groups {
            length = checked_add(length, group.validate()?, "SMSG_UPDATE_LFG_LIST body")?;
        }
        for player in &self.players {
            length = checked_add(length, player.validate()?, "SMSG_UPDATE_LFG_LIST body")?;
        }
        Ok(length)
    }

    /// Encodes the complete update after all count/selector/size checks.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.lfg_type)?;
        writer.write_u32_le(self.dungeon_id)?;
        writer.write_u8(self.update_type)?;
        if self.update_type != 0 {
            writer.write_u32_le(count_u32(self.deleted_guids.len(), "deleted GUIDs")?)?;
            for guid in &self.deleted_guids {
                writer.write_u64_le(guid.value())?;
            }
        }
        writer.write_u32_le(count_u32(self.groups.len(), "LFG groups")?)?;
        writer.write_u32_le(self.group_unknown)?;
        for group in &self.groups {
            group.write(&mut writer)?;
        }
        writer.write_u32_le(count_u32(self.players.len(), "LFG players")?)?;
        writer.write_u32_le(self.player_unknown)?;
        for player in &self.players {
            player.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
