//! Sentinel-delimited achievement and criteria lists.

use std::collections::TryReserveError;

use super::AchievementError;
use super::types::{
    AchievementId, AchievementRecord, AchievementStreamTerminator, CriteriaId, CriteriaProgress,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, PackedCalendarTime};

const COMPLETED_RECORD_BYTES: usize = 8;
const MINIMUM_PROGRESS_RECORD_BYTES_AFTER_ID: usize = 18;
const PROGRESS_RECORD_FIXED_BYTES: usize = 16;

/// Both native signed-sentinel lists, in wire order.
///
/// The completed list is records of `i32 achievement_id, u32 packed_date`,
/// terminated by any negative `i32`. It is followed by an in-progress list of
/// `i32 criteria_id, packed counter GUID, packed player GUID, four raw u32
/// values`, also terminated by any negative `i32`. Each exact terminator word
/// is retained. Lists have no wire count or arbitrary codec cap.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct AchievementData {
    completed: Vec<AchievementRecord>,
    completed_terminator: AchievementStreamTerminator,
    in_progress: Vec<CriteriaProgress>,
    progress_terminator: AchievementStreamTerminator,
}

impl AchievementData {
    /// Constructs both lists using canonical all-ones terminators.
    pub fn new(completed: Vec<AchievementRecord>, in_progress: Vec<CriteriaProgress>) -> Self {
        Self {
            completed,
            completed_terminator: AchievementStreamTerminator::END,
            in_progress,
            progress_terminator: AchievementStreamTerminator::END,
        }
    }

    /// Constructs both lists with explicitly validated negative terminators.
    pub fn with_terminators(
        completed: Vec<AchievementRecord>,
        completed_terminator: AchievementStreamTerminator,
        in_progress: Vec<CriteriaProgress>,
        progress_terminator: AchievementStreamTerminator,
    ) -> Self {
        Self {
            completed,
            completed_terminator,
            in_progress,
            progress_terminator,
        }
    }

    /// Borrows completed records in wire order.
    #[must_use]
    pub fn completed(&self) -> &[AchievementRecord] {
        &self.completed
    }

    /// Returns the exact completed-list terminator bits.
    pub const fn completed_terminator(&self) -> AchievementStreamTerminator {
        self.completed_terminator
    }

    /// Borrows progress records in wire order.
    #[must_use]
    pub fn in_progress(&self) -> &[CriteriaProgress] {
        &self.in_progress
    }

    /// Returns the exact in-progress-list terminator bits.
    pub const fn progress_terminator(&self) -> AchievementStreamTerminator {
        self.progress_terminator
    }

    /// Decodes completed records, their terminator, then progress records and
    /// their terminator from the current checked reader position.
    pub(super) fn read_from(reader: &mut Reader<'_>) -> Result<Self, AchievementError> {
        let (completed, completed_terminator) = read_completed(reader)?;
        let (in_progress, progress_terminator) = read_progress(reader)?;
        Ok(Self::with_terminators(
            completed,
            completed_terminator,
            in_progress,
            progress_terminator,
        ))
    }

    /// Returns checked size for both record streams and their two sentinels.
    ///
    /// # Errors
    /// Returns [`AchievementError::LengthOverflow`] if size arithmetic exceeds
    /// platform capacity.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        let mut length = 8_usize;
        for _ in &self.completed {
            length = length.checked_add(COMPLETED_RECORD_BYTES).ok_or(
                AchievementError::LengthOverflow {
                    field: "completed achievement records",
                },
            )?;
        }
        for record in &self.in_progress {
            length = length
                .checked_add(4)
                .and_then(|length| length.checked_add(record.counter.encoded_packed_len()))
                .and_then(|length| length.checked_add(record.player.encoded_packed_len()))
                .and_then(|length| length.checked_add(PROGRESS_RECORD_FIXED_BYTES))
                .ok_or(AchievementError::LengthOverflow {
                    field: "in-progress criteria records",
                })?;
        }
        Ok(length)
    }

    /// Writes both lists using exact stored terminator words.
    pub(super) fn write_to(&self, writer: &mut Writer) -> Result<(), AchievementError> {
        for record in &self.completed {
            writer.write_u32_le(record.id.value())?;
            writer.write_u32_le(record.completed_at.bits())?;
        }
        writer.write_u32_le(self.completed_terminator.bits())?;
        for record in &self.in_progress {
            writer.write_u32_le(record.id.value())?;
            record.counter.write_packed(writer)?;
            record.player.write_packed(writer)?;
            writer.write_u32_le(record.flags)?;
            writer.write_u32_le(record.occurred_at.bits())?;
            writer.write_u32_le(record.time_elapsed)?;
            writer.write_u32_le(record.time_elapsed_2)?;
        }
        writer.write_u32_le(self.progress_terminator.bits())?;
        Ok(())
    }
}

fn read_completed(
    reader: &mut Reader<'_>,
) -> Result<(Vec<AchievementRecord>, AchievementStreamTerminator), AchievementError> {
    let mut records = Vec::new();
    loop {
        let wire_id = reader.read_i32_le()?;
        if wire_id < 0 {
            let bits = u32::from_le_bytes(wire_id.to_le_bytes());
            return Ok((records, AchievementStreamTerminator::try_from(bits)?));
        }
        reader.require_remaining(4)?;
        let id = u32::try_from(wire_id).map_err(|_| AchievementError::LengthOverflow {
            field: "nonnegative achievement ID",
        })?;
        let id = AchievementId::try_from(id)?;
        let completed_at = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        records
            .try_reserve(1)
            .map_err(|source: TryReserveError| AchievementError::Allocation {
                field: "completed achievements",
                source,
            })?;
        records.push(AchievementRecord::new(id, completed_at));
    }
}

fn read_progress(
    reader: &mut Reader<'_>,
) -> Result<(Vec<CriteriaProgress>, AchievementStreamTerminator), AchievementError> {
    let mut records = Vec::new();
    loop {
        let wire_id = reader.read_i32_le()?;
        if wire_id < 0 {
            let bits = u32::from_le_bytes(wire_id.to_le_bytes());
            return Ok((records, AchievementStreamTerminator::try_from(bits)?));
        }
        reader.require_remaining(MINIMUM_PROGRESS_RECORD_BYTES_AFTER_ID)?;
        let id = u32::try_from(wire_id).map_err(|_| AchievementError::LengthOverflow {
            field: "nonnegative criteria ID",
        })?;
        let id = CriteriaId::try_from(id)?;
        let counter = Guid::read_packed(reader)?;
        let player = Guid::read_packed(reader)?;
        let flags = reader.read_u32_le()?;
        let occurred_at = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let time_elapsed = reader.read_u32_le()?;
        let time_elapsed_2 = reader.read_u32_le()?;
        records
            .try_reserve(1)
            .map_err(|source: TryReserveError| AchievementError::Allocation {
                field: "in-progress criteria",
                source,
            })?;
        records.push(CriteriaProgress::new(
            id,
            counter,
            player,
            flags,
            occurred_at,
            time_elapsed,
            time_elapsed_2,
        ));
    }
}

/// Full achievement state (`SMSG_ALL_ACHIEVEMENT_DATA`, S→C, opcode `0x047D`).
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAllAchievementData {
    /// Completed and in-progress sentinel streams.
    pub data: AchievementData,
}

impl SmsgAllAchievementData {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x047D;

    /// Decodes exactly one complete ordered data body.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, or trailing-byte errors. Record
    /// parsing is bounded by the supplied input; each loop consumes a signed
    /// ID and every nonnegative record consumes its complete fixed/packed body.
    pub fn decode_body(input: &[u8]) -> Result<Self, AchievementError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AchievementError> {
        Ok(Self {
            data: AchievementData::read_from(reader)?,
        })
    }

    /// Returns the exact checked body length.
    ///
    /// # Errors
    /// Returns [`AchievementError::LengthOverflow`] if size arithmetic exceeds
    /// platform capacity.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        self.data.encoded_body_len()
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or writer errors; no partial buffer
    /// escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, AchievementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.data.write_to(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Inspected player state (`SMSG_RESPOND_INSPECT_ACHIEVEMENTS`, S→C, `0x046C`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRespondInspectAchievements {
    /// Inspected player's packed GUID.
    pub player: Guid,
    /// Completed and in-progress sentinel streams.
    pub data: AchievementData,
}

impl SmsgRespondInspectAchievements {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x046C;

    /// Constructs an inspect response.
    pub fn new(player: Guid, data: AchievementData) -> Self {
        Self { player, data }
    }

    /// Decodes packed player GUID followed by both complete ordered streams.
    ///
    /// # Errors
    /// Returns typed packed-GUID, truncation, allocation, or trailing-byte
    /// errors. No caller-owned state is mutated.
    pub fn decode_body(input: &[u8]) -> Result<Self, AchievementError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AchievementError> {
        let player = Guid::read_packed(reader)?;
        let data = AchievementData::read_from(reader)?;
        Ok(Self { player, data })
    }

    /// Returns the checked complete-body length.
    ///
    /// # Errors
    /// Returns [`AchievementError::LengthOverflow`] if size arithmetic exceeds
    /// platform capacity.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        self.player
            .encoded_packed_len()
            .checked_add(self.data.encoded_body_len()?)
            .ok_or(AchievementError::LengthOverflow {
                field: "SMSG_RESPOND_INSPECT_ACHIEVEMENTS body",
            })
    }

    /// Encodes packed player GUID followed by both data streams.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or writer errors; no partial buffer
    /// escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, AchievementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.player.write_packed(&mut writer)?;
        self.data.write_to(&mut writer)?;
        Ok(writer.finish())
    }
}
