//! `PvP` scores, log data, and score-related notifications.

use std::collections::TryReserveError;

use super::BattlegroundError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

fn decode_empty(input: &[u8]) -> Result<(), BattlegroundError> {
    Reader::new(input).finish()?;
    Ok(())
}

fn encode_empty() -> Result<Vec<u8>, BattlegroundError> {
    Ok(Writer::with_capacity(0)?.finish())
}

/// `SMSG_BATTLEFIELD_PORT_DENIED` (S→C, opcode `0x014B`), active empty handler.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldPortDenied;

impl SmsgBattlefieldPortDenied {
    /// Decodes the exact empty body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        encode_empty()
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The empty body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(0)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(0)?)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x014B;
}

/// `SMSG_REMOVED_FROM_PVP_QUEUE` (S→C, opcode `0x0170`), raw reason word.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRemovedFromPvpQueue {
    /// Raw removal reason.
    pub reason: u32,
}

impl SmsgRemovedFromPvpQueue {
    /// Decodes the exact four-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let reason = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { reason })
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(4)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.reason)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(4)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x0170;
}

/// `SMSG_PVP_CREDIT` (S→C, opcode `0x028C`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPvpCredit {
    /// Honor award.
    pub honor_points: u32,
    /// Credited victim's complete GUID.
    pub victim: Guid,
    /// Raw `PvP` rank catalog value.
    pub rank: u32,
}

impl SmsgPvpCredit {
    /// Decodes the exact 16-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            honor_points: reader.read_u32_le()?,
            victim: Guid::new(reader.read_u64_le()?),
            rank: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(16)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.honor_points)?;
        writer.write_u64_le(self.victim.value())?;
        writer.write_u32_le(self.rank)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(16)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x028C;
}

/// Raw three-word arena rating block in an arena `PvP` log.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct ArenaTeamRatings {
    /// Current team rating word.
    pub team_rating: u32,
    /// New team rating word.
    pub new_team_rating: u32,
    /// Average matchmaking rating word.
    pub average_matchmaking_rating: u32,
}

/// Arena team metadata preceding player scores.
///
/// The containing `MSG_PVP_LOG_DATA` codec limits each NUL-terminated name to
/// 96 wire bytes, matching the native client's fixed destination capacity.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct ArenaTeamInfo {
    /// Three raw rating words.
    pub ratings: ArenaTeamRatings,
    /// Raw team name, without its wire NUL.
    pub name: WireCString,
}

/// Battleground player score record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct BattlegroundPvpScore {
    /// Scored player's complete GUID.
    pub player: Guid,
    /// Killing blows.
    pub killing_blows: u32,
    /// Honorable kills.
    pub honorable_kills: u32,
    /// Deaths.
    pub deaths: u32,
    /// Bonus honor.
    pub bonus_honor: u32,
    /// Damage done.
    pub damage_done: u32,
    /// Healing done.
    pub healing_done: u32,
    /// Objective count and raw values.
    pub objectives: Vec<u32>,
}

/// Arena player score record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ArenaPvpScore {
    /// Scored player's complete GUID.
    pub player: Guid,
    /// Killing blows.
    pub killing_blows: u32,
    /// Raw arena-team selector.
    pub team: u8,
    /// Damage done.
    pub damage_done: u32,
    /// Healing done.
    pub healing_done: u32,
    /// Objective count and raw values.
    pub objectives: Vec<u32>,
}

/// Score layout selected by the PvP-log arena octet.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum PvpScore {
    /// Non-arena battleground score.
    Battleground(BattlegroundPvpScore),
    /// Arena score.
    Arena(ArenaPvpScore),
}

impl PvpScore {
    fn encoded_len(&self) -> Result<usize, BattlegroundError> {
        let (fixed, objectives) = match self {
            Self::Battleground(score) => (36_usize, &score.objectives),
            Self::Arena(score) => (25_usize, &score.objectives),
        };
        let _ = u32::try_from(objectives.len()).map_err(|_| BattlegroundError::LengthOverflow {
            field: "PvP objective count u32",
        })?;
        let objective_bytes =
            objectives
                .len()
                .checked_mul(4)
                .ok_or(BattlegroundError::LengthOverflow {
                    field: "PvP objective bytes",
                })?;
        fixed
            .checked_add(objective_bytes)
            .ok_or(BattlegroundError::LengthOverflow {
                field: "PvP score body",
            })
    }

    fn write(&self, writer: &mut Writer) -> Result<(), BattlegroundError> {
        match self {
            Self::Battleground(score) => {
                writer.write_u64_le(score.player.value())?;
                writer.write_u32_le(score.killing_blows)?;
                writer.write_u32_le(score.honorable_kills)?;
                writer.write_u32_le(score.deaths)?;
                writer.write_u32_le(score.bonus_honor)?;
                writer.write_u32_le(score.damage_done)?;
                writer.write_u32_le(score.healing_done)?;
                write_objectives(&score.objectives, writer)?;
            }
            Self::Arena(score) => {
                writer.write_u64_le(score.player.value())?;
                writer.write_u32_le(score.killing_blows)?;
                writer.write_u8(score.team)?;
                writer.write_u32_le(score.damage_done)?;
                writer.write_u32_le(score.healing_done)?;
                write_objectives(&score.objectives, writer)?;
            }
        }
        Ok(())
    }
}

fn write_objectives(values: &[u32], writer: &mut Writer) -> Result<(), BattlegroundError> {
    let count = u32::try_from(values.len()).map_err(|_| BattlegroundError::LengthOverflow {
        field: "PvP objective count u32",
    })?;
    writer.write_u32_le(count)?;
    for value in values {
        writer.write_u32_le(*value)?;
    }
    Ok(())
}

fn read_objectives(
    reader: &mut Reader<'_>,
    minimum_remaining: usize,
) -> Result<Vec<u32>, BattlegroundError> {
    let count = reader.read_u32_le()?;
    let count = usize::try_from(count).map_err(|_| BattlegroundError::CountTooLarge {
        field: "PvP objectives",
        count,
    })?;
    Ok(reader.read_u32_vec(count, minimum_remaining)?)
}

/// `MSG_PVP_LOG_DATA` server body (S→C, opcode `0x02E0`).
///
/// Score records use one of two layouts selected by any nonzero arena octet.
/// Native initialization allocates 80 score-record pointer slots, while its
/// receiver follows the declared count without validating it against 80. This
/// codec rejects larger counts as a fixed-storage safety bound before allocation
/// or iteration; it is not an observed native count check.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPvpLogData {
    arena_selector: u8,
    arena_teams: Option<[ArenaTeamInfo; 2]>,
    completed_selector: u8,
    winner: Option<u8>,
    scores: Vec<PvpScore>,
}

impl SmsgPvpLogData {
    /// Constructs a `PvP` log while validating selectors, score variants, and
    /// arena team names against the native 96-byte NUL-inclusive destination.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn new(
        arena_selector: u8,
        arena_teams: Option<[ArenaTeamInfo; 2]>,
        completed_selector: u8,
        winner: Option<u8>,
        scores: Vec<PvpScore>,
    ) -> Result<Self, BattlegroundError> {
        if (arena_selector != 0) != arena_teams.is_some() {
            return Err(BattlegroundError::ConditionalMismatch {
                selector: u32::from(arena_selector),
                field: "arena team metadata",
            });
        }
        if (completed_selector != 0) != winner.is_some() {
            return Err(BattlegroundError::ConditionalMismatch {
                selector: u32::from(completed_selector),
                field: "PvP winner",
            });
        }
        let score_count =
            u32::try_from(scores.len()).map_err(|_| BattlegroundError::LengthOverflow {
                field: "PvP score count u32",
            })?;
        if score_count > 80 {
            return Err(BattlegroundError::CountLimitExceeded {
                field: "PvP score records",
                count: score_count,
                maximum: 80,
            });
        }
        for team in arena_teams.as_ref().into_iter().flatten() {
            if team.name.encoded_nul_len()? > 96 {
                return Err(BattlegroundError::StringTooLong {
                    field: "arena team name",
                    maximum: 96,
                });
            }
        }
        for score in &scores {
            match (arena_selector != 0, score) {
                (false, PvpScore::Battleground(_)) | (true, PvpScore::Arena(_)) => {}
                _ => {
                    return Err(BattlegroundError::VariantMismatch {
                        selector: u32::from(arena_selector),
                        field: "PvP score record",
                    });
                }
            }
        }
        Ok(Self {
            arena_selector,
            arena_teams,
            completed_selector,
            winner,
            scores,
        })
    }

    /// Returns the raw arena selector.
    #[must_use]
    pub const fn arena_selector(&self) -> u8 {
        self.arena_selector
    }

    /// Returns arena-team blocks when selected.
    #[must_use]
    pub fn arena_teams(&self) -> Option<&[ArenaTeamInfo; 2]> {
        self.arena_teams.as_ref()
    }

    /// Returns the raw completed selector.
    #[must_use]
    pub const fn completed_selector(&self) -> u8 {
        self.completed_selector
    }

    /// Returns the winner octet when selected.
    #[must_use]
    pub const fn winner(&self) -> Option<u8> {
        self.winner
    }

    /// Returns player score records in wire order.
    #[must_use]
    pub fn scores(&self) -> &[PvpScore] {
        &self.scores
    }

    /// Decodes one complete `PvP` log body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        let arena_selector = reader.read_u8()?;
        let arena_teams = read_arena_teams(reader, arena_selector)?;
        let completed_selector = reader.read_u8()?;
        let winner = if completed_selector == 0 {
            None
        } else {
            Some(reader.read_u8()?)
        };
        let count = reader.read_u32_le()?;
        let scores = read_scores(reader, arena_selector, count)?;
        Self::new(
            arena_selector,
            arena_teams,
            completed_selector,
            winner,
            scores,
        )
    }

    /// Encodes the validated log body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let length = self.encoded_body_len()?;
        let count =
            u32::try_from(self.scores.len()).map_err(|_| BattlegroundError::LengthOverflow {
                field: "PvP score count u32",
            })?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_u8(self.arena_selector)?;
        if let Some(teams) = &self.arena_teams {
            for team in teams {
                writer.write_u32_le(team.ratings.team_rating)?;
                writer.write_u32_le(team.ratings.new_team_rating)?;
                writer.write_u32_le(team.ratings.average_matchmaking_rating)?;
            }
            for team in teams {
                team.name.write_terminated(&mut writer)?;
            }
        }
        writer.write_u8(self.completed_selector)?;
        if let Some(winner) = self.winner {
            writer.write_u8(winner)?;
        }
        writer.write_u32_le(count)?;
        for score in &self.scores {
            score.write(&mut writer)?;
        }
        Ok(writer.finish())
    }

    /// Returns checked body size, including names and scores; each objective count must fit `u32`.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, an unrepresentable objective count, or checked size and write errors.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        let mut length = 1_usize;
        if let Some(teams) = &self.arena_teams {
            length = length
                .checked_add(24)
                .ok_or(BattlegroundError::LengthOverflow {
                    field: "arena rating blocks",
                })?;
            for team in teams {
                length = length.checked_add(team.name.encoded_nul_len()?).ok_or(
                    BattlegroundError::LengthOverflow {
                        field: "arena team names",
                    },
                )?;
            }
        }
        length = length
            .checked_add(1)
            .and_then(|size| size.checked_add(usize::from(self.winner.is_some())))
            .and_then(|size| size.checked_add(4))
            .ok_or(BattlegroundError::LengthOverflow {
                field: "PvP log header",
            })?;
        for score in &self.scores {
            length = length.checked_add(score.encoded_len()?).ok_or(
                BattlegroundError::LengthOverflow {
                    field: "PvP log scores",
                },
            )?;
        }
        Ok(length)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x02E0;
}

fn read_arena_teams(
    reader: &mut Reader<'_>,
    arena_selector: u8,
) -> Result<Option<[ArenaTeamInfo; 2]>, BattlegroundError> {
    if arena_selector == 0 {
        return Ok(None);
    }
    let mut ratings = [ArenaTeamRatings::default(); 2];
    for team in &mut ratings {
        team.team_rating = reader.read_u32_le()?;
        team.new_team_rating = reader.read_u32_le()?;
        team.average_matchmaking_rating = reader.read_u32_le()?;
    }
    let first_name = read_team_name(reader)?;
    let second_name = read_team_name(reader)?;
    let [first_ratings, second_ratings] = ratings;
    Ok(Some([
        ArenaTeamInfo {
            ratings: first_ratings,
            name: first_name,
        },
        ArenaTeamInfo {
            ratings: second_ratings,
            name: second_name,
        },
    ]))
}

fn read_scores(
    reader: &mut Reader<'_>,
    arena_selector: u8,
    count: u32,
) -> Result<Vec<PvpScore>, BattlegroundError> {
    if count > 80 {
        return Err(BattlegroundError::CountLimitExceeded {
            field: "PvP score records",
            count,
            maximum: 80,
        });
    }
    let minimum_record_bytes = if arena_selector == 0 {
        36_usize
    } else {
        25_usize
    };
    let count_usize = usize::try_from(count).map_err(|_| BattlegroundError::CountTooLarge {
        field: "PvP score records",
        count,
    })?;
    let required =
        count_usize
            .checked_mul(minimum_record_bytes)
            .ok_or(BattlegroundError::LengthOverflow {
                field: "PvP score minimum bytes",
            })?;
    let available = reader.remaining()?;
    if required > available {
        return Err(BattlegroundError::CountInfeasible {
            field: "PvP score records",
            count,
            required,
            available,
        });
    }
    let mut scores = Vec::new();
    scores
        .try_reserve_exact(count_usize)
        .map_err(|source: TryReserveError| BattlegroundError::Allocation {
            field: "PvP score records",
            source,
        })?;
    let mut records_after_current = count_usize;
    for _ in 0..count_usize {
        records_after_current =
            records_after_current
                .checked_sub(1)
                .ok_or(BattlegroundError::LengthOverflow {
                    field: "remaining PvP score records",
                })?;
        let minimum_remaining = records_after_current
            .checked_mul(minimum_record_bytes)
            .ok_or(BattlegroundError::LengthOverflow {
                field: "remaining PvP score records minimum bytes",
            })?;
        if arena_selector == 0 {
            scores.push(PvpScore::Battleground(BattlegroundPvpScore {
                player: Guid::new(reader.read_u64_le()?),
                killing_blows: reader.read_u32_le()?,
                honorable_kills: reader.read_u32_le()?,
                deaths: reader.read_u32_le()?,
                bonus_honor: reader.read_u32_le()?,
                damage_done: reader.read_u32_le()?,
                healing_done: reader.read_u32_le()?,
                objectives: read_objectives(reader, minimum_remaining)?,
            }));
        } else {
            scores.push(PvpScore::Arena(ArenaPvpScore {
                player: Guid::new(reader.read_u64_le()?),
                killing_blows: reader.read_u32_le()?,
                team: reader.read_u8()?,
                damage_done: reader.read_u32_le()?,
                healing_done: reader.read_u32_le()?,
                objectives: read_objectives(reader, minimum_remaining)?,
            }));
        }
    }
    Ok(scores)
}

fn read_team_name(reader: &mut Reader<'_>) -> Result<WireCString, BattlegroundError> {
    let bytes = WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 96, 0)?;
    if bytes.encoded_nul_len()? > 96 {
        return Err(BattlegroundError::StringTooLong {
            field: "arena team name",
            maximum: 96,
        });
    }
    Ok(bytes)
}

/// `SMSG_REPORT_PVP_AFK_RESULT` (S→C, opcode `0x03E5`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgReportPvpAfkResult {
    /// Raw report result.
    pub result: u8,
    /// Raw additional result byte.
    pub unknown1: u8,
    /// Raw additional result byte.
    pub unknown2: u8,
    /// Associated player's complete GUID.
    pub player: Guid,
}

impl SmsgReportPvpAfkResult {
    /// Decodes the exact 11-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            result: reader.read_u8()?,
            unknown1: reader.read_u8()?,
            unknown2: reader.read_u8()?,
            player: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(11)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.result)?;
        writer.write_u8(self.unknown1)?;
        writer.write_u8(self.unknown2)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(11)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x03E5;
}

/// `SMSG_BATTLEGROUND_INFO_THROTTLED` (S→C, opcode `0x04A6`), active empty handler.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlegroundInfoThrottled;

impl SmsgBattlegroundInfoThrottled {
    /// Decodes the exact empty body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        encode_empty()
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The empty body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(0)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(0)?)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04A6;
}
