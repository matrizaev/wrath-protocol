//! Wire message: `SMSG_QUEST_QUERY_RESPONSE` (S→C, opcode `0x005D`).

use super::QuestError;
use super::records::{QuestItemReward, QuestObjective, QuestRequiredItem};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Vector2, WireCString};

struct QuestQueryObjectiveTail {
    objectives: [QuestObjective; 4],
    item_requirements: [QuestRequiredItem; 6],
    objective_texts: [WireCString; 4],
}

/// Fixed build-12340 quest-template response body (`SMSG_QUEST_QUERY_RESPONSE`, S→C, opcode `0x005D`).
///
/// The fixed arrays have native cardinalities 4, 6, 5, 5, 5, 4, 6 and 4;
/// required-item records contain only item ID and count. Nine NUL-terminated
/// raw byte strings follow the fixed prefix and nested fixed records. Fields
/// preserve raw words, enum-like values and float bits.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestQueryResponse {
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw quest-method word.
    pub quest_method: u32,
    /// Raw quest-level word.
    pub quest_level: u32,
    /// Raw minimum quest-level word.
    pub minimum_quest_level: u32,
    /// Raw zone or quest-sort word.
    pub zone_or_sort: u32,
    /// Raw quest-type word.
    pub quest_type: u32,
    /// Raw suggested-player count.
    pub suggested_players: u32,
    /// Raw reputation-objective faction identifier.
    pub reputation_objective_faction: u32,
    /// Raw reputation-objective value.
    pub reputation_objective_value: u32,
    /// Raw required-opposite-reputation faction identifier.
    pub required_opposite_faction: u32,
    /// Raw required-opposite-reputation value.
    pub required_opposite_reputation_value: u32,
    /// Raw next quest in chain.
    pub next_quest_in_chain: u32,
    /// Raw XP difficulty identifier.
    pub xp_id: u32,
    /// Raw money reward.
    pub money_reward: u32,
    /// Raw maximum-level money reward.
    pub max_level_money_reward: u32,
    /// Raw reward spell identifier.
    pub reward_spell: u32,
    /// Raw casted reward spell identifier.
    pub casted_reward_spell: u32,
    /// Raw honor reward.
    pub honor_reward: u32,
    /// Honor multiplier as original IEEE-754 bits.
    pub honor_reward_multiplier: F32Bits,
    /// Raw source item identifier.
    pub source_item_id: u32,
    /// Raw quest flags.
    pub quest_flags: u32,
    /// Raw title reward identifier.
    pub title_reward: u32,
    /// Raw players-slain word.
    pub players_slain: u32,
    /// Raw bonus-talent word.
    pub bonus_talents: u32,
    /// Raw bonus-arena-points word.
    pub bonus_arena_points: u32,
    /// Preserved unknown word.
    pub unknown: u32,
    /// Four fixed item/count reward records.
    pub rewards: [QuestItemReward; 4],
    /// Six fixed choice-item/count reward records.
    pub choice_rewards: [QuestItemReward; 6],
    /// Five raw reputation-faction identifiers.
    pub reputation_rewards: [u32; 5],
    /// Five raw reputation amounts.
    pub reputation_reward_amounts: [u32; 5],
    /// Five raw reputation overrides.
    pub reputation_reward_overrides: [u32; 5],
    /// Raw map identifier for the point of interest.
    pub point_map_id: u32,
    /// Point coordinates as two lossless float words.
    pub position: Vector2,
    /// Raw point-option word.
    pub point_option: u32,
    /// Raw title bytes, excluding NUL terminator.
    pub title: WireCString,
    /// Raw objective-summary bytes, excluding NUL terminator.
    pub objective_text: WireCString,
    /// Raw quest-details bytes, excluding NUL terminator.
    pub details: WireCString,
    /// Raw quest-end bytes, excluding NUL terminator.
    pub end_text: WireCString,
    /// Raw completion-text bytes, excluding NUL terminator.
    pub completed_text: WireCString,
    /// Four fixed objective records.
    pub objectives: [QuestObjective; 4],
    /// Six fixed required-item records, each containing item ID and count.
    pub item_requirements: [QuestRequiredItem; 6],
    /// Four fixed raw objective-text strings, excluding terminators.
    pub objective_texts: [WireCString; 4],
}

impl SmsgQuestQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x005D;

    const FIXED_BODY_LEN: usize = 372;

    /// Decodes one complete quest-template body.
    ///
    /// The fixed non-string fields occupy 372 bytes; nine NUL-terminated
    /// strings add their bytes and one terminator each. Arrays have fixed
    /// cardinalities and no count prefixes. No arbitrary string cap is imposed.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, primitive, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let [
            quest_id,
            quest_method,
            quest_level,
            minimum_quest_level,
            zone_or_sort,
            quest_type,
            suggested_players,
            reputation_objective_faction,
            reputation_objective_value,
            required_opposite_faction,
            required_opposite_reputation_value,
            next_quest_in_chain,
            xp_id,
            money_reward,
            max_level_money_reward,
            reward_spell,
            casted_reward_spell,
            honor_reward,
            honor_reward_multiplier_bits,
            source_item_id,
            quest_flags,
            title_reward,
            players_slain,
            bonus_talents,
            bonus_arena_points,
            unknown,
        ] = read_u32_array_26(reader)?;

        let mut rewards = [QuestItemReward::default(); 4];
        for reward in &mut rewards {
            *reward = QuestItemReward::decode(reader)?;
        }
        let mut choice_rewards = [QuestItemReward::default(); 6];
        for reward in &mut choice_rewards {
            *reward = QuestItemReward::decode(reader)?;
        }
        let reputation_rewards = read_u32_array_5(reader)?;
        let reputation_reward_amounts = read_u32_array_5(reader)?;
        let reputation_reward_overrides = read_u32_array_5(reader)?;
        let point_map_id = reader.read_u32_le()?;
        let position = Vector2::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        let point_option = reader.read_u32_le()?;
        let title = read_c_string(reader)?;
        let objective_text = read_c_string(reader)?;
        let details = read_c_string(reader)?;
        let end_text = read_c_string(reader)?;
        let completed_text = read_c_string(reader)?;

        let objective_tail = read_objective_tail(reader)?;

        Ok(Self {
            quest_id,
            quest_method,
            quest_level,
            minimum_quest_level,
            zone_or_sort,
            quest_type,
            suggested_players,
            reputation_objective_faction,
            reputation_objective_value,
            required_opposite_faction,
            required_opposite_reputation_value,
            next_quest_in_chain,
            xp_id,
            money_reward,
            max_level_money_reward,
            reward_spell,
            casted_reward_spell,
            honor_reward,
            honor_reward_multiplier: F32Bits::from_bits(honor_reward_multiplier_bits),
            source_item_id,
            quest_flags,
            title_reward,
            players_slain,
            bonus_talents,
            bonus_arena_points,
            unknown,
            rewards,
            choice_rewards,
            reputation_rewards,
            reputation_reward_amounts,
            reputation_reward_overrides,
            point_map_id,
            position,
            point_option,
            title,
            objective_text,
            details,
            end_text,
            completed_text,
            objectives: objective_tail.objectives,
            item_requirements: objective_tail.item_requirements,
            objective_texts: objective_tail.objective_texts,
        })
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// Returns string terminator or checked-size errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        let mut length = Self::FIXED_BODY_LEN;
        for value in [
            &self.title,
            &self.objective_text,
            &self.details,
            &self.end_text,
            &self.completed_text,
        ] {
            length = add_string_length(length, value)?;
        }
        for value in &self.objective_texts {
            length = add_string_length(length, value)?;
        }
        Ok(length)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns string, checked-size, or output-allocation errors; no partial
    /// buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u32_le(self.quest_method)?;
        writer.write_u32_le(self.quest_level)?;
        writer.write_u32_le(self.minimum_quest_level)?;
        writer.write_u32_le(self.zone_or_sort)?;
        writer.write_u32_le(self.quest_type)?;
        writer.write_u32_le(self.suggested_players)?;
        writer.write_u32_le(self.reputation_objective_faction)?;
        writer.write_u32_le(self.reputation_objective_value)?;
        writer.write_u32_le(self.required_opposite_faction)?;
        writer.write_u32_le(self.required_opposite_reputation_value)?;
        writer.write_u32_le(self.next_quest_in_chain)?;
        writer.write_u32_le(self.xp_id)?;
        writer.write_u32_le(self.money_reward)?;
        writer.write_u32_le(self.max_level_money_reward)?;
        writer.write_u32_le(self.reward_spell)?;
        writer.write_u32_le(self.casted_reward_spell)?;
        writer.write_u32_le(self.honor_reward)?;
        writer.write_u32_le(self.honor_reward_multiplier.bits())?;
        writer.write_u32_le(self.source_item_id)?;
        writer.write_u32_le(self.quest_flags)?;
        writer.write_u32_le(self.title_reward)?;
        writer.write_u32_le(self.players_slain)?;
        writer.write_u32_le(self.bonus_talents)?;
        writer.write_u32_le(self.bonus_arena_points)?;
        writer.write_u32_le(self.unknown)?;
        for reward in &self.rewards {
            reward.encode(&mut writer)?;
        }
        for reward in &self.choice_rewards {
            reward.encode(&mut writer)?;
        }
        write_u32_array(&mut writer, &self.reputation_rewards)?;
        write_u32_array(&mut writer, &self.reputation_reward_amounts)?;
        write_u32_array(&mut writer, &self.reputation_reward_overrides)?;
        writer.write_u32_le(self.point_map_id)?;
        for component in self.position.components() {
            writer.write_u32_le(component.bits())?;
        }
        writer.write_u32_le(self.point_option)?;
        write_c_string(&mut writer, &self.title)?;
        write_c_string(&mut writer, &self.objective_text)?;
        write_c_string(&mut writer, &self.details)?;
        write_c_string(&mut writer, &self.end_text)?;
        write_c_string(&mut writer, &self.completed_text)?;
        for objective in &self.objectives {
            objective.encode(&mut writer)?;
        }
        for requirement in &self.item_requirements {
            requirement.encode(&mut writer)?;
        }
        for text in &self.objective_texts {
            write_c_string(&mut writer, text)?;
        }
        Ok(writer.finish())
    }
}

fn read_objective_tail(reader: &mut Reader<'_>) -> Result<QuestQueryObjectiveTail, QuestError> {
    let mut objectives = [QuestObjective::default(); 4];
    for objective in &mut objectives {
        *objective = QuestObjective::decode(reader)?;
    }
    let mut item_requirements = [QuestRequiredItem::default(); 6];
    for requirement in &mut item_requirements {
        *requirement = QuestRequiredItem::decode(reader)?;
    }
    let objective_texts = [
        read_c_string(reader)?,
        read_c_string(reader)?,
        read_c_string(reader)?,
        read_c_string(reader)?,
    ];
    Ok(QuestQueryObjectiveTail {
        objectives,
        item_requirements,
        objective_texts,
    })
}

fn read_u32_array_26(reader: &mut Reader<'_>) -> Result<[u32; 26], QuestError> {
    let mut values = [0; 26];
    for value in &mut values {
        *value = reader.read_u32_le()?;
    }
    Ok(values)
}

fn read_u32_array_5(reader: &mut Reader<'_>) -> Result<[u32; 5], QuestError> {
    Ok([
        reader.read_u32_le()?,
        reader.read_u32_le()?,
        reader.read_u32_le()?,
        reader.read_u32_le()?,
        reader.read_u32_le()?,
    ])
}

fn write_u32_array(writer: &mut Writer, values: &[u32; 5]) -> Result<(), QuestError> {
    for value in values {
        writer.write_u32_le(*value)?;
    }
    Ok(())
}

fn read_c_string(reader: &mut Reader<'_>) -> Result<WireCString, QuestError> {
    let bytes = WireCString::read_terminated_bytes(reader)?;
    WireCString::try_from_bytes(bytes).map_err(QuestError::from)
}

fn write_c_string(writer: &mut Writer, value: &WireCString) -> Result<(), QuestError> {
    value.write_terminated(writer).map_err(QuestError::from)
}

fn add_string_length(length: usize, value: &WireCString) -> Result<usize, QuestError> {
    length
        .checked_add(value.encoded_nul_len()?)
        .ok_or(QuestError::LengthOverflow {
            field: "quest response strings",
        })
}
