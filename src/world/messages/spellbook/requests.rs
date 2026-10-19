//! Client talent and legacy skill-buy request bodies.

use std::collections::TryReserveError;

use super::{SkillId, SpellbookError, TalentId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client talent-learning request (`CMSG_LEARN_TALENT`, C→S, `0x0251`).
///
/// Body is raw talent ID and requested rank, each `u32`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLearnTalent {
    talent: TalentId,
    requested_rank: u32,
}

impl CmsgLearnTalent {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0251;

    /// Constructs lossless request fields.
    pub const fn new(talent: TalentId, requested_rank: u32) -> Self {
        Self {
            talent,
            requested_rank,
        }
    }

    /// Returns talent identifier.
    pub const fn talent(self) -> TalentId {
        self.talent
    }

    /// Returns raw requested rank.
    #[must_use]
    pub const fn requested_rank(self) -> u32 {
        self.requested_rank
    }

    /// Decodes exactly eight body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::new(TalentId::new(reader.read_u32_le()?), reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes request without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.talent.value())?;
        writer.write_u32_le(self.requested_rank)?;
        Ok(writer.finish())
    }
}

/// Client skill-tier purchase (`CMSG_SKILL_BUY_STEP`, C→S, `0x021F`).
///
/// Native build-12340 sender emits one raw `u32` skill-line identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSkillBuyStep {
    skill: SkillId,
}

impl CmsgSkillBuyStep {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x021F;

    /// Constructs request without skill-catalog validation.
    pub const fn new(skill: SkillId) -> Self {
        Self { skill }
    }

    /// Returns skill-line identifier.
    pub const fn skill(self) -> SkillId {
        self.skill
    }

    /// Decodes exactly four body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::new(SkillId::new(reader.read_u32_le()?));
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes exact request bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.skill.value())?;
        Ok(writer.finish())
    }
}

/// One raw skill/rank pair in `CMSG_SKILL_BUY_RANK`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SkillBuyRankEntry {
    /// Skill-line identifier.
    pub skill: SkillId,
    /// Raw rank value emitted by native client.
    pub rank: u32,
}

/// Client skill-rank purchase list (`CMSG_SKILL_BUY_RANK`, C→S, `0x0220`).
///
/// Body is `u32` record count, then `{ skill: u32, rank: u32 }` records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSkillBuyRank {
    entries: Vec<SkillBuyRankEntry>,
}

impl CmsgSkillBuyRank {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0220;

    /// Constructs request after validating the `u32` count width.
    ///
    /// # Errors
    /// Returns `CountOverflow` if entry count exceeds `u32::MAX`.
    pub fn try_new(entries: Vec<SkillBuyRankEntry>) -> Result<Self, SpellbookError> {
        count_u32(entries.len())?;
        Ok(Self { entries })
    }

    /// Borrows skill/rank entries in wire order.
    #[must_use]
    pub fn entries(&self) -> &[SkillBuyRankEntry] {
        &self.entries
    }

    /// Decodes one complete counted request.
    ///
    /// Checks the full fixed-width record region before allocating or looping.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, allocation, or checked-size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let count = reader.read_u32_le()?;
        let count_usize = usize::try_from(count).map_err(|_| SpellbookError::LengthOverflow {
            field: "skill-buy-rank count conversion",
        })?;
        let records_length = count_usize
            .checked_mul(8)
            .ok_or(SpellbookError::LengthOverflow {
                field: "skill-buy-rank records",
            })?;
        reader.require_remaining(records_length)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count_usize)
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "skill-buy-rank entries",
                source,
            })?;
        for _ in 0..count {
            entries.push(SkillBuyRankEntry {
                skill: SkillId::new(reader.read_u32_le()?),
                rank: reader.read_u32_le()?,
            });
        }
        reader.finish()?;
        Self::try_new(entries)
    }

    /// Returns checked exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        count_u32(self.entries.len())?;
        self.entries
            .len()
            .checked_mul(8)
            .and_then(|records| records.checked_add(4))
            .ok_or(SpellbookError::LengthOverflow {
                field: "skill-buy-rank body",
            })
    }

    /// Encodes count and skill/rank pairs.
    ///
    /// # Errors
    /// Returns count-width, checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellbookError> {
        let count = count_u32(self.entries.len())?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for entry in &self.entries {
            writer.write_u32_le(entry.skill.value())?;
            writer.write_u32_le(entry.rank)?;
        }
        Ok(writer.finish())
    }
}

fn count_u32(count: usize) -> Result<u32, SpellbookError> {
    u32::try_from(count).map_err(|_| SpellbookError::CountOverflow {
        field: "skill-buy-rank entries",
        count,
        maximum: usize::try_from(u32::MAX).unwrap_or(usize::MAX),
    })
}
