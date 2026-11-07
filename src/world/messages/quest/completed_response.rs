//! Completed-quests query response (`SMSG_QUERY_QUESTS_COMPLETED_RESPONSE`, opcode `0x0501`).

use std::collections::TryReserveError;
use std::convert::TryFrom;

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server response containing counted raw quest IDs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQueryQuestsCompletedResponse {
    quest_ids: Vec<u32>,
}

impl SmsgQueryQuestsCompletedResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0501;

    /// Creates a response, rejecting counts not representable by wire u32.
    ///
    /// # Errors
    /// Returns [`QuestError::CountTooLarge`] if ID count exceeds `u32::MAX`.
    pub fn new(quest_ids: Vec<u32>) -> Result<Self, QuestError> {
        u32::try_from(quest_ids.len()).map_err(|_| QuestError::CountTooLarge {
            field: "completed quest IDs",
            count: quest_ids.len(),
            maximum: u32::MAX,
        })?;
        Ok(Self { quest_ids })
    }

    /// Returns quest IDs in wire order.
    #[must_use]
    pub fn quest_ids(&self) -> &[u32] {
        &self.quest_ids
    }

    /// Decodes u32 count followed by that many raw u32 quest IDs.
    ///
    /// Checks count feasibility against remaining bytes before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, count-feasibility, allocation, or trailing-byte
    /// errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let wire_count = reader.read_u32_le()?;
        let count = usize::try_from(wire_count).map_err(|_| QuestError::LengthOverflow {
            field: "completed quest count conversion",
        })?;
        let required_bytes = count.checked_mul(4).ok_or(QuestError::LengthOverflow {
            field: "completed quest IDs",
        })?;
        let remaining = reader.remaining()?;
        if required_bytes > remaining {
            return Err(QuestError::CountInfeasible {
                field: "completed quest IDs",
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
                field: "completed quest response body",
            })
    }

    /// Encodes count followed by little-endian raw quest IDs.
    ///
    /// # Errors
    /// Returns count or output-allocation errors. No partial buffer escapes on
    /// failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let count = u32::try_from(self.quest_ids.len()).map_err(|_| QuestError::CountTooLarge {
            field: "completed quest IDs",
            count: self.quest_ids.len(),
            maximum: u32::MAX,
        })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for quest_id in &self.quest_ids {
            writer.write_u32_le(*quest_id)?;
        }
        Ok(writer.finish())
    }
}
