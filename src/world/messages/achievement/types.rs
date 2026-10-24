//! Validated IDs and lossless achievement stream records.

use super::AchievementError;
use crate::types::{Guid, PackedCalendarTime};

/// Achievement identifier admitted in a sentinel-delimited data stream.
///
/// Native reads IDs as signed `i32`; every value with the high bit set is a
/// stream terminator. Nonnegative IDs, including zero, are retained verbatim.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AchievementId(u32);

impl AchievementId {
    /// Returns the raw nonnegative signed-wire identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for AchievementId {
    type Error = AchievementError;

    /// Rejects values reserved by the native signed stream terminator rule.
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if i32::try_from(value).is_err() {
            return Err(AchievementError::InvalidRecordId {
                field: "achievement",
                value,
            });
        }
        Ok(Self(value))
    }
}

/// Criteria identifier admitted in a sentinel-delimited progress stream.
///
/// The high bit is reserved as the native negative-ID stream terminator.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CriteriaId(u32);

impl CriteriaId {
    /// Returns the raw nonnegative signed-wire identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for CriteriaId {
    type Error = AchievementError;

    /// Rejects values reserved by the native signed stream terminator rule.
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if i32::try_from(value).is_err() {
            return Err(AchievementError::InvalidRecordId {
                field: "criteria",
                value,
            });
        }
        Ok(Self(value))
    }
}

/// Exact negative signed word ending one achievement-data stream.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AchievementStreamTerminator(u32);

impl AchievementStreamTerminator {
    /// Canonical all-ones terminator emitted by matching server writers.
    pub const END: Self = Self(u32::MAX);

    /// Returns the exact raw terminator bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }
}

impl Default for AchievementStreamTerminator {
    fn default() -> Self {
        Self::END
    }
}

impl TryFrom<u32> for AchievementStreamTerminator {
    type Error = AchievementError;

    /// Accepts any signed-negative value and preserves its exact bits.
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if i32::try_from(value).is_ok() {
            return Err(AchievementError::InvalidStreamTerminator { value });
        }
        Ok(Self(value))
    }
}

/// One completed achievement record in a full or inspect data body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AchievementRecord {
    /// Nonnegative achievement ID.
    pub id: AchievementId,
    /// Raw packed calendar word supplied with the achievement.
    pub completed_at: PackedCalendarTime,
}

impl AchievementRecord {
    /// Constructs a record after its signed-wire ID has been validated.
    pub const fn new(id: AchievementId, completed_at: PackedCalendarTime) -> Self {
        Self { id, completed_at }
    }
}

/// One in-progress criterion record in a full or inspect data body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CriteriaProgress {
    /// Nonnegative criterion ID.
    pub id: CriteriaId,
    /// Raw packed counter GUID, including zero.
    pub counter: Guid,
    /// Player GUID associated with this progress record.
    pub player: Guid,
    /// Raw flags word; unknown bits are preserved.
    pub flags: u32,
    /// Raw packed calendar word.
    pub occurred_at: PackedCalendarTime,
    /// Raw first elapsed-time word.
    pub time_elapsed: u32,
    /// Raw second elapsed-time word.
    pub time_elapsed_2: u32,
}

impl CriteriaProgress {
    /// Constructs one progress record with all raw values retained.
    pub const fn new(
        id: CriteriaId,
        counter: Guid,
        player: Guid,
        flags: u32,
        occurred_at: PackedCalendarTime,
        time_elapsed: u32,
        time_elapsed_2: u32,
    ) -> Self {
        Self {
            id,
            counter,
            player,
            flags,
            occurred_at,
            time_elapsed,
            time_elapsed_2,
        }
    }
}
