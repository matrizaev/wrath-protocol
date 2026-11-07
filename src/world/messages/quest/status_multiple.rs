//! Multiple quest-giver status response (`SMSG_QUESTGIVER_STATUS_MULTIPLE`, opcode `0x0418`).

use std::collections::TryReserveError;
use std::convert::TryFrom;

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One full-GUID quest giver and its raw status octet.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestGiverStatusReport {
    npc: Guid,
    status: u8,
}

impl QuestGiverStatusReport {
    /// Creates a report without filtering status catalog values.
    pub const fn new(npc: Guid, status: u8) -> Self {
        Self { npc, status }
    }

    /// Returns the full quest-giver GUID.
    pub const fn npc(&self) -> Guid {
        self.npc
    }

    /// Returns the raw dialog-status octet.
    #[must_use]
    pub const fn status(&self) -> u8 {
        self.status
    }
}

/// Server response with counted quest-giver status reports.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverStatusMultiple {
    statuses: Vec<QuestGiverStatusReport>,
}

impl SmsgQuestgiverStatusMultiple {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0418;

    /// Creates a response with no application count cap.
    ///
    /// # Errors
    /// Returns [`QuestError::CountTooLarge`] if report count exceeds `u32::MAX`.
    pub fn new(statuses: Vec<QuestGiverStatusReport>) -> Result<Self, QuestError> {
        u32::try_from(statuses.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest-giver status reports",
            count: statuses.len(),
            maximum: u32::MAX,
        })?;
        Ok(Self { statuses })
    }

    /// Returns reports in wire order.
    #[must_use]
    pub fn statuses(&self) -> &[QuestGiverStatusReport] {
        &self.statuses
    }

    /// Decodes u32 count followed by full-GUID/u8 records.
    ///
    /// Checks minimum count feasibility against remaining bytes before
    /// allocation. Status octets remain raw; no application count cap applies.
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
            field: "quest-giver status count conversion",
        })?;
        let required_bytes = count.checked_mul(9).ok_or(QuestError::LengthOverflow {
            field: "quest-giver status reports",
        })?;
        let remaining = reader.remaining()?;
        if required_bytes > remaining {
            return Err(QuestError::CountInfeasible {
                field: "quest-giver status reports",
                count,
                needed: required_bytes,
                remaining,
            });
        }
        let mut statuses = Vec::new();
        statuses
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
        for _ in 0..count {
            let npc = Guid::new(reader.read_u64_le()?);
            let status = reader.read_u8()?;
            statuses.push(QuestGiverStatusReport { npc, status });
        }
        Ok(Self { statuses })
    }

    /// Returns exact body length including count prefix.
    ///
    /// # Errors
    /// Returns typed length-overflow error if size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        self.statuses
            .len()
            .checked_mul(9)
            .and_then(|length| length.checked_add(4))
            .ok_or(QuestError::LengthOverflow {
                field: "quest-giver status body",
            })
    }

    /// Encodes count followed by full 64-bit GUID and raw status octet records.
    ///
    /// # Errors
    /// Returns count or output-allocation errors. No partial buffer escapes on
    /// failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let count = u32::try_from(self.statuses.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest-giver status reports",
            count: self.statuses.len(),
            maximum: u32::MAX,
        })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for report in &self.statuses {
            writer.write_u64_le(report.npc.value())?;
            writer.write_u8(report.status)?;
        }
        Ok(writer.finish())
    }
}
