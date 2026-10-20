//! Quest POI query request (`CMSG_QUEST_POI_QUERY`, opcode `0x01E3`).

use std::collections::TryReserveError;
use std::convert::TryFrom;

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request containing counted raw quest IDs for POI lookup.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestPoiQuery {
    quest_ids: Vec<u32>,
}

impl CmsgQuestPoiQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x01E3;

    /// Creates a request, rejecting counts not representable by wire u32.
    ///
    /// # Errors
    /// Returns [`QuestError::CountTooLarge`] if ID count exceeds `u32::MAX`.
    pub fn new(quest_ids: Vec<u32>) -> Result<Self, QuestError> {
        u32::try_from(quest_ids.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest POI query IDs",
            count: quest_ids.len(),
            maximum: u32::MAX,
        })?;
        Ok(Self { quest_ids })
    }

    /// Returns requested quest IDs in wire order, including duplicates.
    #[must_use]
    pub fn quest_ids(&self) -> &[u32] {
        &self.quest_ids
    }

    /// Decodes a complete u32 count followed by that many u32 quest IDs.
    ///
    /// Checks count feasibility against remaining body bytes before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, count-feasibility, allocation, or trailing-byte
    /// errors. `AzerothCore`'s quest-log maximum is application policy and is not
    /// imposed here.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let wire_count = reader.read_u32_le()?;
        let count = usize::try_from(wire_count).map_err(|_| QuestError::LengthOverflow {
            field: "quest POI query count conversion",
        })?;
        let required_bytes = count.checked_mul(4).ok_or(QuestError::LengthOverflow {
            field: "quest POI query IDs",
        })?;
        let remaining = reader.remaining()?;
        if required_bytes > remaining {
            return Err(QuestError::CountInfeasible {
                field: "quest POI query IDs",
                count,
                needed: required_bytes,
                remaining,
            });
        }
        let mut quest_ids = Vec::new();
        quest_ids
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
        for _ in 0..count {
            quest_ids.push(reader.read_u32_le()?);
        }
        reader.finish()?;
        Ok(Self { quest_ids })
    }

    /// Returns exact body length including count prefix.
    ///
    /// # Errors
    /// Returns a typed length-overflow error if size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        self.quest_ids
            .len()
            .checked_mul(4)
            .and_then(|length| length.checked_add(4))
            .ok_or(QuestError::LengthOverflow {
                field: "quest POI query body",
            })
    }

    /// Encodes a u32 count followed by quest IDs as little-endian u32 values.
    ///
    /// # Errors
    /// Returns count, size, or output-allocation errors. No partial buffer escapes
    /// on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let count = u32::try_from(self.quest_ids.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest POI query IDs",
            count: self.quest_ids.len(),
            maximum: u32::MAX,
        })?;
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(count)?;
        for quest_id in &self.quest_ids {
            writer.write_u32_le(*quest_id)?;
        }
        Ok(writer.finish())
    }
}
