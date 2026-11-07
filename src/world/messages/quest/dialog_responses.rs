//! `SMSG_QUESTGIVER_QUEST_DETAILS` (S→C, opcode `0x0188`) and
//! `SMSG_QUESTGIVER_OFFER_REWARD` (S→C, opcode `0x018D`) counted bodies.

use std::collections::TryReserveError;

use super::QuestError;
use super::records::{QuestDetailsEmote, QuestGiverReward, QuestItemRequirement, QuestOfferEmote};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, WireCString};

/// Quest detail display (`SMSG_QUESTGIVER_QUEST_DETAILS`, S→C, opcode `0x0188`).
///
/// Two u32-counted reward lists contain 12-byte records; final emotes use a
/// separate u32 count and 8-byte records. Three fixed reputation arrays each
/// contain five u32 words. Text fields are raw NUL-terminated byte strings.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverQuestDetails {
    /// Full questgiver GUID.
    pub guid: Guid,
    /// Full secondary GUID, including zero when transmitted.
    pub guid2: Guid,
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw title bytes, excluding terminator.
    pub title: WireCString,
    /// Raw details bytes, excluding terminator.
    pub details: WireCString,
    /// Raw objective-summary bytes, excluding terminator.
    pub objectives: WireCString,
    /// Auto-finish `Bool<u8>` field.
    pub auto_finish: bool,
    /// Raw quest flags.
    pub quest_flags: u32,
    /// Raw suggested-player count.
    pub suggested_players: u32,
    /// Raw finished-state octet.
    pub is_finished: u8,
    /// Variable choice-reward records.
    pub choice_item_rewards: Vec<QuestGiverReward>,
    /// Variable item-reward records.
    pub item_rewards: Vec<QuestGiverReward>,
    /// Raw money reward.
    pub money_reward: u32,
    /// Raw experience reward.
    pub experience_reward: u32,
    /// Raw honor reward.
    pub honor_reward: u32,
    /// Honor multiplier as original IEEE-754 bits.
    pub honor_reward_multiplier: F32Bits,
    /// Raw reward spell identifier.
    pub reward_spell: u32,
    /// Raw casted-spell identifier.
    pub casted_spell: u32,
    /// Raw title reward identifier.
    pub title_reward: u32,
    /// Raw talent reward.
    pub talent_reward: u32,
    /// Raw arena-point reward.
    pub arena_point_reward: u32,
    /// Preserved unknown word.
    pub unknown2: u32,
    /// Five raw reputation-faction identifiers.
    pub reward_factions: [u32; 5],
    /// Five raw reputation values.
    pub reward_reputations: [u32; 5],
    /// Five raw reputation overrides.
    pub reward_reputations_override: [u32; 5],
    /// Variable emote records.
    pub emotes: Vec<QuestDetailsEmote>,
}

impl SmsgQuestgiverQuestDetails {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0188;

    const FIXED_BODY_LEN: usize = 142;

    /// Decodes one complete body.
    ///
    /// Each counted record region is checked against remaining bytes before
    /// allocation or iteration. Rewards are 12 bytes; emotes are 8 bytes.
    ///
    /// # Errors
    /// Returns typed truncation, count-feasibility, boolean, allocation,
    /// string-terminator, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let guid = Guid::read_full(reader)?;
        let guid2 = Guid::read_full(reader)?;
        let quest_id = reader.read_u32_le()?;
        let title = read_c_string(reader)?;
        let details = read_c_string(reader)?;
        let objectives = read_c_string(reader)?;
        let auto_finish = read_bool_u8(reader, "auto_finish")?;
        let quest_flags = reader.read_u32_le()?;
        let suggested_players = reader.read_u32_le()?;
        let is_finished = reader.read_u8()?;
        let choice_item_rewards = read_giver_rewards(reader, "choice_item_rewards")?;
        let item_rewards = read_giver_rewards(reader, "item_rewards")?;
        let money_reward = reader.read_u32_le()?;
        let experience_reward = reader.read_u32_le()?;
        let honor_reward = reader.read_u32_le()?;
        let honor_reward_multiplier = F32Bits::from_bits(reader.read_u32_le()?);
        let reward_spell = reader.read_u32_le()?;
        let casted_spell = reader.read_u32_le()?;
        let title_reward = reader.read_u32_le()?;
        let talent_reward = reader.read_u32_le()?;
        let arena_point_reward = reader.read_u32_le()?;
        let unknown2 = reader.read_u32_le()?;
        let reward_factions = read_u32_array_5(reader)?;
        let reward_reputations = read_u32_array_5(reader)?;
        let reward_reputations_override = read_u32_array_5(reader)?;
        let emotes = read_details_emotes(reader)?;

        Ok(Self {
            guid,
            guid2,
            quest_id,
            title,
            details,
            objectives,
            auto_finish,
            quest_flags,
            suggested_players,
            is_finished,
            choice_item_rewards,
            item_rewards,
            money_reward,
            experience_reward,
            honor_reward,
            honor_reward_multiplier,
            reward_spell,
            casted_spell,
            title_reward,
            talent_reward,
            arena_point_reward,
            unknown2,
            reward_factions,
            reward_reputations,
            reward_reputations_override,
            emotes,
        })
    }

    /// Returns exact body length, validating counts fit native u32 fields.
    ///
    /// # Errors
    /// Returns count, string, or checked-size errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        let mut length = Self::FIXED_BODY_LEN;
        for text in [&self.title, &self.details, &self.objectives] {
            length = add_string_length(length, text)?;
        }
        length = add_counted_length(
            length,
            self.choice_item_rewards.len(),
            QuestGiverReward::ENCODED_LEN,
            "choice_item_rewards",
        )?;
        length = add_counted_length(
            length,
            self.item_rewards.len(),
            QuestGiverReward::ENCODED_LEN,
            "item_rewards",
        )?;
        add_counted_length(
            length,
            self.emotes.len(),
            QuestDetailsEmote::ENCODED_LEN,
            "emotes",
        )
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns count, boolean, string, checked-size, or output-allocation
    /// errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let body_len = self.encoded_body_len()?;
        let choice_count = wire_count(self.choice_item_rewards.len(), "choice_item_rewards")?;
        let item_count = wire_count(self.item_rewards.len(), "item_rewards")?;
        let emote_count = wire_count(self.emotes.len(), "emotes")?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u64_le(self.guid2.value())?;
        writer.write_u32_le(self.quest_id)?;
        write_c_string(&mut writer, &self.title)?;
        write_c_string(&mut writer, &self.details)?;
        write_c_string(&mut writer, &self.objectives)?;
        writer.write_u8(u8::from(self.auto_finish))?;
        writer.write_u32_le(self.quest_flags)?;
        writer.write_u32_le(self.suggested_players)?;
        writer.write_u8(self.is_finished)?;
        writer.write_u32_le(choice_count)?;
        for reward in &self.choice_item_rewards {
            reward.encode(&mut writer)?;
        }
        writer.write_u32_le(item_count)?;
        for reward in &self.item_rewards {
            reward.encode(&mut writer)?;
        }
        writer.write_u32_le(self.money_reward)?;
        writer.write_u32_le(self.experience_reward)?;
        writer.write_u32_le(self.honor_reward)?;
        writer.write_u32_le(self.honor_reward_multiplier.bits())?;
        writer.write_u32_le(self.reward_spell)?;
        writer.write_u32_le(self.casted_spell)?;
        writer.write_u32_le(self.title_reward)?;
        writer.write_u32_le(self.talent_reward)?;
        writer.write_u32_le(self.arena_point_reward)?;
        writer.write_u32_le(self.unknown2)?;
        write_u32_array_5(&mut writer, &self.reward_factions)?;
        write_u32_array_5(&mut writer, &self.reward_reputations)?;
        write_u32_array_5(&mut writer, &self.reward_reputations_override)?;
        writer.write_u32_le(emote_count)?;
        for emote in &self.emotes {
            emote.encode(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// Quest reward offer (`SMSG_QUESTGIVER_OFFER_REWARD`, S→C, opcode `0x018D`).
///
/// Emote and reward counts are u32. Native code reads declared counts without
/// enforcing `wow_messages`' presentation range 0–4; codec accepts any count whose
/// complete records fit the body. Reward records are 12 bytes and emotes 8.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverOfferReward {
    /// Full questgiver GUID.
    pub npc: Guid,
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw title bytes, excluding terminator.
    pub title: WireCString,
    /// Raw offer text bytes, excluding terminator.
    pub offer_reward_text: WireCString,
    /// Auto-finish `Bool<u8>` field.
    pub auto_finish: bool,
    /// Raw quest flags.
    pub flags1: u32,
    /// Raw suggested-player count.
    pub suggested_players: u32,
    /// Variable emote records; no 0–4 application cap is applied.
    pub emotes: Vec<QuestOfferEmote>,
    /// Variable choice-item requirement records.
    pub choice_item_rewards: Vec<QuestItemRequirement>,
    /// Variable item requirement records.
    pub item_rewards: Vec<QuestItemRequirement>,
    /// Raw money reward.
    pub money_reward: u32,
    /// Raw experience reward.
    pub experience_reward: u32,
    /// Raw honor reward.
    pub honor_reward: u32,
    /// Honor multiplier as original IEEE-754 bits.
    pub honor_reward_multiplier: F32Bits,
    /// Preserved unknown word.
    pub unknown1: u32,
    /// Raw reward spell identifier.
    pub reward_spell: u32,
    /// Raw reward-cast spell identifier.
    pub reward_spell_cast: u32,
    /// Raw title reward identifier.
    pub title_reward: u32,
    /// Raw talent reward.
    pub reward_talents: u32,
    /// Raw arena-point reward.
    pub reward_arena_points: u32,
    /// Raw reputation mask.
    pub reward_reputation_mask: u32,
    /// Five raw reputation-faction identifiers.
    pub reward_factions: [u32; 5],
    /// Five raw reputation values.
    pub reward_reputations: [u32; 5],
    /// Five raw reputation overrides.
    pub reward_reputations_override: [u32; 5],
}

impl SmsgQuestgiverOfferReward {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x018D;

    const FIXED_BODY_LEN: usize = 137;

    /// Decodes one complete body.
    ///
    /// Every u32 count is checked against its fixed record width and remaining
    /// bytes before allocation or iteration. No arbitrary/native UI count cap.
    ///
    /// # Errors
    /// Returns typed truncation, count-feasibility, boolean, allocation,
    /// string-terminator, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let npc = Guid::read_full(reader)?;
        let quest_id = reader.read_u32_le()?;
        let title = read_c_string(reader)?;
        let offer_reward_text = read_c_string(reader)?;
        let auto_finish = read_bool_u8(reader, "auto_finish")?;
        let flags1 = reader.read_u32_le()?;
        let suggested_players = reader.read_u32_le()?;
        let emotes = read_offer_emotes(reader)?;
        let choice_item_rewards = read_item_requirements(reader, "choice_item_rewards")?;
        let item_rewards = read_item_requirements(reader, "item_rewards")?;
        let money_reward = reader.read_u32_le()?;
        let experience_reward = reader.read_u32_le()?;
        let honor_reward = reader.read_u32_le()?;
        let honor_reward_multiplier = F32Bits::from_bits(reader.read_u32_le()?);
        let unknown1 = reader.read_u32_le()?;
        let reward_spell = reader.read_u32_le()?;
        let reward_spell_cast = reader.read_u32_le()?;
        let title_reward = reader.read_u32_le()?;
        let reward_talents = reader.read_u32_le()?;
        let reward_arena_points = reader.read_u32_le()?;
        let reward_reputation_mask = reader.read_u32_le()?;
        let reward_factions = read_u32_array_5(reader)?;
        let reward_reputations = read_u32_array_5(reader)?;
        let reward_reputations_override = read_u32_array_5(reader)?;

        Ok(Self {
            npc,
            quest_id,
            title,
            offer_reward_text,
            auto_finish,
            flags1,
            suggested_players,
            emotes,
            choice_item_rewards,
            item_rewards,
            money_reward,
            experience_reward,
            honor_reward,
            honor_reward_multiplier,
            unknown1,
            reward_spell,
            reward_spell_cast,
            title_reward,
            reward_talents,
            reward_arena_points,
            reward_reputation_mask,
            reward_factions,
            reward_reputations,
            reward_reputations_override,
        })
    }

    /// Returns exact body length, validating all count fields fit u32.
    ///
    /// # Errors
    /// Returns count, string, or checked-size errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        let mut length = Self::FIXED_BODY_LEN;
        length = add_string_length(length, &self.title)?;
        length = add_string_length(length, &self.offer_reward_text)?;
        length = add_counted_length(
            length,
            self.emotes.len(),
            QuestOfferEmote::ENCODED_LEN,
            "emotes",
        )?;
        length = add_counted_length(
            length,
            self.choice_item_rewards.len(),
            QuestItemRequirement::ENCODED_LEN,
            "choice_item_rewards",
        )?;
        add_counted_length(
            length,
            self.item_rewards.len(),
            QuestItemRequirement::ENCODED_LEN,
            "item_rewards",
        )
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns count, boolean, string, checked-size, or output-allocation
    /// errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let body_len = self.encoded_body_len()?;
        let emote_count = wire_count(self.emotes.len(), "emotes")?;
        let choice_count = wire_count(self.choice_item_rewards.len(), "choice_item_rewards")?;
        let item_count = wire_count(self.item_rewards.len(), "item_rewards")?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.npc.value())?;
        writer.write_u32_le(self.quest_id)?;
        write_c_string(&mut writer, &self.title)?;
        write_c_string(&mut writer, &self.offer_reward_text)?;
        writer.write_u8(u8::from(self.auto_finish))?;
        writer.write_u32_le(self.flags1)?;
        writer.write_u32_le(self.suggested_players)?;
        writer.write_u32_le(emote_count)?;
        for emote in &self.emotes {
            emote.encode(&mut writer)?;
        }
        writer.write_u32_le(choice_count)?;
        for reward in &self.choice_item_rewards {
            reward.encode(&mut writer)?;
        }
        writer.write_u32_le(item_count)?;
        for reward in &self.item_rewards {
            reward.encode(&mut writer)?;
        }
        writer.write_u32_le(self.money_reward)?;
        writer.write_u32_le(self.experience_reward)?;
        writer.write_u32_le(self.honor_reward)?;
        writer.write_u32_le(self.honor_reward_multiplier.bits())?;
        writer.write_u32_le(self.unknown1)?;
        writer.write_u32_le(self.reward_spell)?;
        writer.write_u32_le(self.reward_spell_cast)?;
        writer.write_u32_le(self.title_reward)?;
        writer.write_u32_le(self.reward_talents)?;
        writer.write_u32_le(self.reward_arena_points)?;
        writer.write_u32_le(self.reward_reputation_mask)?;
        write_u32_array_5(&mut writer, &self.reward_factions)?;
        write_u32_array_5(&mut writer, &self.reward_reputations)?;
        write_u32_array_5(&mut writer, &self.reward_reputations_override)?;
        Ok(writer.finish())
    }
}

fn read_giver_rewards(
    reader: &mut Reader<'_>,
    field: &'static str,
) -> Result<Vec<QuestGiverReward>, QuestError> {
    let (count, bytes) = take_counted_region(reader, field, QuestGiverReward::ENCODED_LEN)?;
    let mut records = Reader::new(bytes);
    let mut rewards = Vec::new();
    rewards
        .try_reserve_exact(count)
        .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
    for _ in 0..count {
        rewards.push(QuestGiverReward::decode(&mut records)?);
    }
    records.finish()?;
    Ok(rewards)
}

fn read_item_requirements(
    reader: &mut Reader<'_>,
    field: &'static str,
) -> Result<Vec<QuestItemRequirement>, QuestError> {
    let (count, bytes) = take_counted_region(reader, field, QuestItemRequirement::ENCODED_LEN)?;
    let mut records = Reader::new(bytes);
    let mut requirements = Vec::new();
    requirements
        .try_reserve_exact(count)
        .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
    for _ in 0..count {
        requirements.push(QuestItemRequirement::decode(&mut records)?);
    }
    records.finish()?;
    Ok(requirements)
}

fn read_details_emotes(reader: &mut Reader<'_>) -> Result<Vec<QuestDetailsEmote>, QuestError> {
    let (count, bytes) = take_counted_region(reader, "emotes", QuestDetailsEmote::ENCODED_LEN)?;
    let mut records = Reader::new(bytes);
    let mut emotes = Vec::new();
    emotes
        .try_reserve_exact(count)
        .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
    for _ in 0..count {
        emotes.push(QuestDetailsEmote::decode(&mut records)?);
    }
    records.finish()?;
    Ok(emotes)
}

fn read_offer_emotes(reader: &mut Reader<'_>) -> Result<Vec<QuestOfferEmote>, QuestError> {
    let (count, bytes) = take_counted_region(reader, "emotes", QuestOfferEmote::ENCODED_LEN)?;
    let mut records = Reader::new(bytes);
    let mut emotes = Vec::new();
    emotes
        .try_reserve_exact(count)
        .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
    for _ in 0..count {
        emotes.push(QuestOfferEmote::decode(&mut records)?);
    }
    records.finish()?;
    Ok(emotes)
}

fn take_counted_region<'a>(
    reader: &mut Reader<'a>,
    field: &'static str,
    record_width: usize,
) -> Result<(usize, &'a [u8]), QuestError> {
    let raw_count = reader.read_u32_le()?;
    let count = usize::try_from(raw_count).map_err(|_| QuestError::LengthOverflow { field })?;
    let region_len = count
        .checked_mul(record_width)
        .ok_or(QuestError::LengthOverflow { field })?;
    let remaining = reader.remaining()?;
    if region_len > remaining {
        return Err(QuestError::CountInfeasible {
            field,
            count,
            needed: region_len,
            remaining,
        });
    }
    Ok((count, reader.take(region_len)?))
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

fn write_u32_array_5(writer: &mut Writer, values: &[u32; 5]) -> Result<(), QuestError> {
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

fn read_bool_u8(reader: &mut Reader<'_>, field: &'static str) -> Result<bool, QuestError> {
    match reader.read_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(QuestError::InvalidBoolean { field, value }),
    }
}

fn add_string_length(length: usize, value: &WireCString) -> Result<usize, QuestError> {
    length
        .checked_add(value.encoded_nul_len()?)
        .ok_or(QuestError::LengthOverflow {
            field: "quest response strings",
        })
}

fn add_counted_length(
    length: usize,
    count: usize,
    record_width: usize,
    field: &'static str,
) -> Result<usize, QuestError> {
    let _ = wire_count(count, field)?;
    let records_len = count
        .checked_mul(record_width)
        .ok_or(QuestError::LengthOverflow { field })?;
    length
        .checked_add(records_len)
        .ok_or(QuestError::LengthOverflow { field })
}

fn wire_count(count: usize, field: &'static str) -> Result<u32, QuestError> {
    u32::try_from(count).map_err(|_| QuestError::CountTooLarge {
        field,
        count,
        maximum: u32::MAX,
    })
}
