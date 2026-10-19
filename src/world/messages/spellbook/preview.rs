//! Client player and pet talent-preview request bodies.

use std::collections::TryReserveError;

use super::{PreviewTalent, SpellbookError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Player preview-learning request (`CMSG_LEARN_PREVIEW_TALENTS`, C→S, `0x04C1`).
///
/// Body is `u32` count followed by eight-byte talent/rank records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLearnPreviewTalents {
    talents: Vec<PreviewTalent>,
}

impl CmsgLearnPreviewTalents {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04C1;

    /// Constructs request after validating the count width.
    ///
    /// # Errors
    /// Returns `CountOverflow` if talent count exceeds `u32::MAX`.
    pub fn try_new(talents: Vec<PreviewTalent>) -> Result<Self, SpellbookError> {
        count_u32(talents.len(), "preview talents")?;
        Ok(Self { talents })
    }

    /// Borrows preview entries in wire order.
    #[must_use]
    pub fn talents(&self) -> &[PreviewTalent] {
        &self.talents
    }

    /// Decodes one complete counted body.
    ///
    /// Validates the full eight-byte-per-record region before reserving memory.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, allocation, or checked-size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let count = reader.read_u32_le()?;
        let count_usize = usize::try_from(count).map_err(|_| SpellbookError::LengthOverflow {
            field: "player preview count conversion",
        })?;
        let records_length = count_usize
            .checked_mul(8)
            .ok_or(SpellbookError::LengthOverflow {
                field: "player preview records",
            })?;
        reader.require_remaining(records_length)?;
        let mut talents = Vec::new();
        talents
            .try_reserve_exact(count_usize)
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "player preview talents",
                source,
            })?;
        for _ in 0..count {
            talents.push(PreviewTalent::read(&mut reader)?);
        }
        reader.finish()?;
        Self::try_new(talents)
    }

    /// Returns checked exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        count_u32(self.talents.len(), "preview talents")?;
        self.talents
            .len()
            .checked_mul(8)
            .and_then(|records| records.checked_add(4))
            .ok_or(SpellbookError::LengthOverflow {
                field: "player preview body",
            })
    }

    /// Encodes count and records without opcode or framing.
    ///
    /// # Errors
    /// Returns count-width, checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellbookError> {
        let count = count_u32(self.talents.len(), "preview talents")?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for talent in &self.talents {
            talent.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// Pet preview-learning request (`CMSG_LEARN_PREVIEW_TALENTS_PET`, C→S, `0x04C2`).
///
/// Body is full eight-byte pet GUID, `u32` count, then eight-byte records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLearnPreviewTalentsPet {
    pet: Guid,
    talents: Vec<PreviewTalent>,
}

impl CmsgLearnPreviewTalentsPet {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04C2;

    /// Constructs request after validating the count width.
    ///
    /// # Errors
    /// Returns `CountOverflow` if talent count exceeds `u32::MAX`.
    pub fn try_new(pet: Guid, talents: Vec<PreviewTalent>) -> Result<Self, SpellbookError> {
        count_u32(talents.len(), "pet preview talents")?;
        Ok(Self { pet, talents })
    }

    /// Returns full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Borrows preview entries in wire order.
    #[must_use]
    pub fn talents(&self) -> &[PreviewTalent] {
        &self.talents
    }

    /// Decodes one complete counted body.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, allocation, or checked-size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        let count = reader.read_u32_le()?;
        let count_usize = usize::try_from(count).map_err(|_| SpellbookError::LengthOverflow {
            field: "pet preview count conversion",
        })?;
        let records_length = count_usize
            .checked_mul(8)
            .ok_or(SpellbookError::LengthOverflow {
                field: "pet preview records",
            })?;
        reader.require_remaining(records_length)?;
        let mut talents = Vec::new();
        talents
            .try_reserve_exact(count_usize)
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "pet preview talents",
                source,
            })?;
        for _ in 0..count {
            talents.push(PreviewTalent::read(&mut reader)?);
        }
        reader.finish()?;
        Self::try_new(pet, talents)
    }

    /// Returns checked exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        count_u32(self.talents.len(), "pet preview talents")?;
        self.talents
            .len()
            .checked_mul(8)
            .and_then(|records| records.checked_add(12))
            .ok_or(SpellbookError::LengthOverflow {
                field: "pet preview body",
            })
    }

    /// Encodes full GUID, count, and records.
    ///
    /// # Errors
    /// Returns count-width, checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellbookError> {
        let count = count_u32(self.talents.len(), "pet preview talents")?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u32_le(count)?;
        for talent in &self.talents {
            talent.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn count_u32(count: usize, field: &'static str) -> Result<u32, SpellbookError> {
    u32::try_from(count).map_err(|_| SpellbookError::CountOverflow {
        field,
        count,
        maximum: usize::try_from(u32::MAX).unwrap_or(usize::MAX),
    })
}
