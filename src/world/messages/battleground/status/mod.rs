//! Battlefield list and selector-dependent status payloads.

use super::BattlegroundError;
use super::requests::BattlefieldQueueData;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Conditional random-reward words in `SMSG_BATTLEFIELD_LIST`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct BattlefieldRandomRewards {
    /// Raw random-win selector.
    pub has_win: u8,
    /// Random-battleground honor reward.
    pub honor: u32,
    /// Random-battleground arena-point reward.
    pub arena_points: u32,
    /// Honor lost on a random-battleground loss.
    pub honor_lost: u32,
}

/// Selector and conditional random-reward tail, kept invariant as one value.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct BattlefieldListRandom {
    selector: u8,
    rewards: Option<BattlefieldRandomRewards>,
}

impl BattlefieldListRandom {
    /// Constructs the no-tail form; selector must be zero.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn not_random(selector: u8) -> Result<Self, BattlegroundError> {
        if selector != 0 {
            return Err(BattlegroundError::ConditionalMismatch {
                selector: u32::from(selector),
                field: "random rewards",
            });
        }
        Ok(Self {
            selector,
            rewards: None,
        })
    }

    /// Constructs the tail form; every nonzero selector selects its tail.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn random(
        selector: u8,
        rewards: BattlefieldRandomRewards,
    ) -> Result<Self, BattlegroundError> {
        if selector == 0 {
            return Err(BattlegroundError::ConditionalMismatch {
                selector: 0,
                field: "random rewards",
            });
        }
        Ok(Self {
            selector,
            rewards: Some(rewards),
        })
    }

    /// Returns the exact selector octet.
    #[must_use]
    pub const fn selector(self) -> u8 {
        self.selector
    }

    /// Returns selected random-reward fields, if present.
    #[must_use]
    pub const fn rewards(self) -> Option<BattlefieldRandomRewards> {
        self.rewards
    }
}

/// `SMSG_BATTLEFIELD_LIST` (S→C, opcode `0x023D`).
///
/// Native order includes `from_anywhere` before battleground type and min/max
/// level bytes after it. The conditional branch is selected by any nonzero raw
/// random selector. Count is a `u32` number of following `u32` instance IDs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldList {
    /// Battlemaster GUID; zero denotes no specific battlemaster.
    pub battlemaster: Guid,
    /// Raw from-anywhere selector.
    pub from_anywhere: u8,
    /// Battleground type identifier.
    pub battleground_type: u32,
    /// Minimum level byte.
    pub minimum_level: u8,
    /// Maximum level byte.
    pub maximum_level: u8,
    /// Raw holiday-win selector.
    pub has_holiday_win: u8,
    /// Holiday-win honor reward.
    pub holiday_honor: u32,
    /// Holiday-win arena-point reward.
    pub holiday_arena_points: u32,
    /// Holiday-loss honor value.
    pub holiday_honor_lost: u32,
    /// Raw random selector and its selected tail.
    pub random: BattlefieldListRandom,
    instances: Vec<u32>,
}

impl SmsgBattlefieldList {
    /// Constructs a response; instance count is derived from `instances`.
    #[expect(
        clippy::too_many_arguments,
        reason = "flat wire fields remain directly addressable while count and selector invariants stay protected"
    )]
    pub fn new(
        battlemaster: Guid,
        from_anywhere: u8,
        battleground_type: u32,
        minimum_level: u8,
        maximum_level: u8,
        has_holiday_win: u8,
        holiday_honor: u32,
        holiday_arena_points: u32,
        holiday_honor_lost: u32,
        random: BattlefieldListRandom,
        instances: Vec<u32>,
    ) -> Self {
        Self {
            battlemaster,
            from_anywhere,
            battleground_type,
            minimum_level,
            maximum_level,
            has_holiday_win,
            holiday_honor,
            holiday_arena_points,
            holiday_honor_lost,
            random,
            instances,
        }
    }

    /// Decodes one complete native response.
    ///
    /// Declared instance count is checked against remaining body bytes before
    /// allocation. Any nonzero `random` selector consumes its 13-byte tail.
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
        let battlemaster = Guid::new(reader.read_u64_le()?);
        let from_anywhere = reader.read_u8()?;
        let battleground_type = reader.read_u32_le()?;
        let minimum_level = reader.read_u8()?;
        let maximum_level = reader.read_u8()?;
        let has_holiday_win = reader.read_u8()?;
        let holiday_honor = reader.read_u32_le()?;
        let holiday_arena_points = reader.read_u32_le()?;
        let holiday_honor_lost = reader.read_u32_le()?;
        let random_selector = reader.read_u8()?;
        let random = if random_selector == 0 {
            BattlefieldListRandom::not_random(0)?
        } else {
            BattlefieldListRandom::random(
                random_selector,
                BattlefieldRandomRewards {
                    has_win: reader.read_u8()?,
                    honor: reader.read_u32_le()?,
                    arena_points: reader.read_u32_le()?,
                    honor_lost: reader.read_u32_le()?,
                },
            )?
        };
        let count = reader.read_u32_le()?;
        let instances = reader.read_u32_vec(
            usize::try_from(count).map_err(|_| BattlegroundError::CountTooLarge {
                field: "instances",
                count,
            })?,
            0,
        )?;
        Ok(Self::new(
            battlemaster,
            from_anywhere,
            battleground_type,
            minimum_level,
            maximum_level,
            has_holiday_win,
            holiday_honor,
            holiday_arena_points,
            holiday_honor_lost,
            random,
            instances,
        ))
    }

    /// Returns the instance identifiers in wire order.
    #[must_use]
    pub fn instances(&self) -> &[u32] {
        &self.instances
    }

    /// Encodes the response, deriving the `u32` count from `instances`.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let count =
            u32::try_from(self.instances.len()).map_err(|_| BattlegroundError::LengthOverflow {
                field: "instance count u32",
            })?;
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_u64_le(self.battlemaster.value())?;
        writer.write_u8(self.from_anywhere)?;
        writer.write_u32_le(self.battleground_type)?;
        writer.write_u8(self.minimum_level)?;
        writer.write_u8(self.maximum_level)?;
        writer.write_u8(self.has_holiday_win)?;
        writer.write_u32_le(self.holiday_honor)?;
        writer.write_u32_le(self.holiday_arena_points)?;
        writer.write_u32_le(self.holiday_honor_lost)?;
        writer.write_u8(self.random.selector)?;
        if let Some(rewards) = self.random.rewards {
            writer.write_u8(rewards.has_win)?;
            writer.write_u32_le(rewards.honor)?;
            writer.write_u32_le(rewards.arena_points)?;
            writer.write_u32_le(rewards.honor_lost)?;
        }
        writer.write_u32_le(count)?;
        for instance in &self.instances {
            writer.write_u32_le(*instance)?;
        }
        Ok(writer.finish())
    }

    /// Returns checked encoded body length, validating the derived `u32` instance count.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, an unrepresentable instance count, or checked size and write errors.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        let _ =
            u32::try_from(self.instances.len()).map_err(|_| BattlegroundError::LengthOverflow {
                field: "instance count u32",
            })?;
        let tail_len = if self.random.rewards.is_some() { 13 } else { 0 };
        let instances_len =
            self.instances
                .len()
                .checked_mul(4)
                .ok_or(BattlegroundError::LengthOverflow {
                    field: "instance list bytes",
                })?;
        33_usize
            .checked_add(tail_len)
            .and_then(|length| length.checked_add(instances_len))
            .ok_or(BattlegroundError::LengthOverflow {
                field: "battlefield list body",
            })
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x023D;
}

/// Battlefield status tail selected by raw native `u32` status value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum BattlefieldStatusState {
    /// Status 1: average wait and time already queued, both milliseconds.
    WaitQueue {
        /// Average wait time in milliseconds.
        average_wait_ms: u32,
        /// Current time in queue in milliseconds.
        time_in_queue_ms: u32,
    },
    /// Status 2: map, opaque `u64`, then time to removal in milliseconds.
    WaitJoin {
        /// Map identifier.
        map: u32,
        /// Raw joined-queue descriptor.
        joined_queue_data: u64,
        /// Time to remove from queue in milliseconds.
        time_to_remove_ms: u32,
    },
    /// Status 3: map, opaque `u64`, two timers, and raw faction byte.
    InProgress {
        /// Map identifier.
        map: u32,
        /// Raw joined-queue descriptor.
        joined_queue_data: u64,
        /// Time to battleground auto-leave in milliseconds.
        time_to_autoleave_ms: u32,
        /// Elapsed time from battleground start in milliseconds.
        time_from_start_ms: u32,
        /// Raw arena-faction byte.
        faction: u8,
    },
    /// Other raw status values have no status-specific fields.
    Other {
        /// Exact native `u32` selector.
        selector: u32,
    },
}

impl BattlefieldStatusState {
    const fn selector(self) -> u32 {
        match self {
            Self::WaitQueue { .. } => 1,
            Self::WaitJoin { .. } => 2,
            Self::InProgress { .. } => 3,
            Self::Other { selector } => selector,
        }
    }

    const fn tail_len(self) -> usize {
        match self {
            Self::WaitQueue { .. } => 8,
            Self::WaitJoin { .. } => 16,
            Self::InProgress { .. } => 21,
            Self::Other { .. } => 0,
        }
    }
}

/// Status metadata following a nonzero eight-byte queue selector.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct BattlefieldStatusDetails {
    /// Minimum battleground level.
    pub minimum_level: u8,
    /// Maximum battleground level.
    pub maximum_level: u8,
    /// Client instance identifier.
    pub client_instance_id: u32,
    /// Raw rated-match selector.
    pub rated: u8,
    /// Status-specific selector and tail.
    pub state: BattlefieldStatusState,
}

/// `SMSG_BATTLEFIELD_STATUS` (S→C, opcode `0x02D4`).
///
/// Queue descriptor is eight bytes. Zero descriptor ends the 12-byte body;
/// nonzero descriptor selects level/instance/rated/status metadata. Status is
/// a native `u32` (not the source candidate's `u8`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldStatus {
    queue_slot: u32,
    queue_data: BattlefieldQueueData,
    details: Option<BattlefieldStatusDetails>,
}

impl SmsgBattlefieldStatus {
    /// Constructs a status and enforces zero-descriptor/body coupling.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn new(
        queue_slot: u32,
        queue_data: BattlefieldQueueData,
        details: Option<BattlefieldStatusDetails>,
    ) -> Result<Self, BattlegroundError> {
        if queue_data.is_zero() != details.is_none() {
            return Err(BattlegroundError::ConditionalMismatch {
                selector: 0,
                field: "battlefield status descriptor metadata",
            });
        }
        if let Some(metadata) = details {
            let selector = metadata.state.selector();
            if matches!(
                metadata.state,
                BattlefieldStatusState::Other { selector: 1..=3 }
            ) {
                return Err(BattlegroundError::VariantMismatch {
                    selector,
                    field: "battlefield status tail",
                });
            }
        }
        Ok(Self {
            queue_slot,
            queue_data,
            details,
        })
    }

    /// Returns queue slot.
    #[must_use]
    pub const fn queue_slot(self) -> u32 {
        self.queue_slot
    }

    /// Returns the exact eight descriptor bytes as typed fields.
    pub const fn queue_data(self) -> BattlefieldQueueData {
        self.queue_data
    }

    /// Returns nonzero-descriptor metadata, if present.
    #[must_use]
    pub const fn details(self) -> Option<BattlefieldStatusDetails> {
        self.details
    }

    /// Decodes one complete response using native branch selectors.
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
        let queue_slot = reader.read_u32_le()?;
        let queue_data = BattlefieldQueueData::read(reader)?;
        if queue_data.is_zero() {
            return Self::new(queue_slot, queue_data, None);
        }
        let minimum_level = reader.read_u8()?;
        let maximum_level = reader.read_u8()?;
        let client_instance_id = reader.read_u32_le()?;
        let rated = reader.read_u8()?;
        let selector = reader.read_u32_le()?;
        let state = match selector {
            1 => BattlefieldStatusState::WaitQueue {
                average_wait_ms: reader.read_u32_le()?,
                time_in_queue_ms: reader.read_u32_le()?,
            },
            2 => BattlefieldStatusState::WaitJoin {
                map: reader.read_u32_le()?,
                joined_queue_data: reader.read_u64_le()?,
                time_to_remove_ms: reader.read_u32_le()?,
            },
            3 => BattlefieldStatusState::InProgress {
                map: reader.read_u32_le()?,
                joined_queue_data: reader.read_u64_le()?,
                time_to_autoleave_ms: reader.read_u32_le()?,
                time_from_start_ms: reader.read_u32_le()?,
                faction: reader.read_u8()?,
            },
            selector => BattlefieldStatusState::Other { selector },
        };
        Self::new(
            queue_slot,
            queue_data,
            Some(BattlefieldStatusDetails {
                minimum_level,
                maximum_level,
                client_instance_id,
                rated,
                state,
            }),
        )
    }

    /// Encodes the selected status form with checked capacity arithmetic.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.queue_slot)?;
        self.queue_data.write(&mut writer)?;
        if let Some(details) = self.details {
            writer.write_u8(details.minimum_level)?;
            writer.write_u8(details.maximum_level)?;
            writer.write_u32_le(details.client_instance_id)?;
            writer.write_u8(details.rated)?;
            writer.write_u32_le(details.state.selector())?;
            match details.state {
                BattlefieldStatusState::WaitQueue {
                    average_wait_ms,
                    time_in_queue_ms,
                } => {
                    writer.write_u32_le(average_wait_ms)?;
                    writer.write_u32_le(time_in_queue_ms)?;
                }
                BattlefieldStatusState::WaitJoin {
                    map,
                    joined_queue_data,
                    time_to_remove_ms,
                } => {
                    writer.write_u32_le(map)?;
                    writer.write_u64_le(joined_queue_data)?;
                    writer.write_u32_le(time_to_remove_ms)?;
                }
                BattlefieldStatusState::InProgress {
                    map,
                    joined_queue_data,
                    time_to_autoleave_ms,
                    time_from_start_ms,
                    faction,
                } => {
                    writer.write_u32_le(map)?;
                    writer.write_u64_le(joined_queue_data)?;
                    writer.write_u32_le(time_to_autoleave_ms)?;
                    writer.write_u32_le(time_from_start_ms)?;
                    writer.write_u8(faction)?;
                }
                BattlefieldStatusState::Other { .. } => {}
            }
        }
        Ok(writer.finish())
    }

    /// Returns checked selected-form body length.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        let base = if let Some(details) = self.details {
            23_usize.checked_add(details.state.tail_len())
        } else {
            Some(12)
        };
        base.ok_or(BattlegroundError::LengthOverflow {
            field: "battlefield status body",
        })
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x02D4;
}
