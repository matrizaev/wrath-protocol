//! Lossless faction, reputation and experience payload values.

use crate::types::F32Bits;

/// Raw u32 reputation-list index, distinct from a base faction ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ReputationListIndex(u32);

impl ReputationListIndex {
    /// Constructs an index without checking client content tables.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw reputation-list index.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Raw u32 `Faction.dbc` identifier, distinct from a reputation-list index.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct BaseFactionId(u32);

impl BaseFactionId {
    /// Constructs an ID without checking client content tables.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw base faction ID.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Raw 32-bit two's-complement reputation standing word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct StandingBits(u32);

impl StandingBits {
    /// Constructs standing from preserved wire bits.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Constructs standing from a signed observation without a lossy cast.
    pub const fn from_signed(value: i32) -> Self {
        Self(u32::from_le_bytes(value.to_le_bytes()))
    }

    /// Returns the preserved wire bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Interprets bits as a signed little-endian i32 observation.
    #[must_use]
    pub const fn as_signed(self) -> i32 {
        i32::from_le_bytes(self.0.to_le_bytes())
    }
}

/// Lossless raw octet with nonzero truth semantics where native uses a toggle.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct RawToggle(u8);

impl RawToggle {
    /// Constructs a toggle without normalizing its byte.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns the original wire octet.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self.0
    }

    /// Reports whether the observed octet is nonzero.
    #[must_use]
    pub const fn is_set(self) -> bool {
        self.0 != 0
    }
}

/// Watched reputation-list value, including the `u32::MAX` no-faction sentinel.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct WatchedFaction(u32);

impl WatchedFaction {
    /// Constructs a raw watched-faction word.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Constructs the wire sentinel for no watched faction.
    pub const fn none() -> Self {
        Self(u32::MAX)
    }

    /// Returns the exact wire word.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Returns true only for the `u32::MAX` no-faction sentinel.
    #[must_use]
    pub const fn is_none(self) -> bool {
        self.0 == u32::MAX
    }

    /// Returns the index unless this value is the no-faction sentinel.
    #[must_use]
    pub const fn reputation_list_index(self) -> Option<ReputationListIndex> {
        if self.is_none() {
            None
        } else {
            Some(ReputationListIndex::new(self.0))
        }
    }
}

/// One five-byte record in `SMSG_INITIALIZE_FACTIONS`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct FactionInitialization {
    flags: u8,
    standing: StandingBits,
}

impl FactionInitialization {
    /// Constructs one record while preserving all flag and standing bits.
    pub const fn new(flags: u8, standing: StandingBits) -> Self {
        Self { flags, standing }
    }

    /// Returns every raw faction-flag bit.
    #[must_use]
    pub const fn flags(self) -> u8 {
        self.flags
    }

    /// Returns the raw standing word.
    pub const fn standing(self) -> StandingBits {
        self.standing
    }
}

/// One eight-byte record in `SMSG_SET_FACTION_STANDING`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct FactionStandingEntry {
    reputation_list_index: ReputationListIndex,
    standing: StandingBits,
}

impl FactionStandingEntry {
    /// Constructs an entry without interpreting index or standing semantics.
    pub const fn new(reputation_list_index: ReputationListIndex, standing: StandingBits) -> Self {
        Self {
            reputation_list_index,
            standing,
        }
    }

    /// Returns the raw reputation-list index.
    pub const fn reputation_list_index(self) -> ReputationListIndex {
        self.reputation_list_index
    }

    /// Returns the raw signed-standing bits.
    pub const fn standing(self) -> StandingBits {
        self.standing
    }
}

/// One eight-byte record in `SMSG_SET_FORCED_REACTIONS`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ForcedReaction {
    faction_id: BaseFactionId,
    reputation_rank: u32,
}

impl ForcedReaction {
    /// Constructs a record without faction-table or rank validation.
    pub const fn new(faction_id: BaseFactionId, reputation_rank: u32) -> Self {
        Self {
            faction_id,
            reputation_rank,
        }
    }

    /// Returns the raw base faction ID.
    pub const fn faction_id(self) -> BaseFactionId {
        self.faction_id
    }

    /// Returns the raw reputation-rank word.
    #[must_use]
    pub const fn reputation_rank(self) -> u32 {
        self.reputation_rank
    }
}

/// Conditional detail record for a kill XP award.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct KillExperienceDetails {
    experience_without_rested: u32,
    group_bonus: F32Bits,
}

impl KillExperienceDetails {
    /// Constructs kill details with raw experience and float bits.
    pub const fn new(experience_without_rested: u32, group_bonus: F32Bits) -> Self {
        Self {
            experience_without_rested,
            group_bonus,
        }
    }

    /// Returns experience before rested/bonus additions.
    #[must_use]
    pub const fn experience_without_rested(self) -> u32 {
        self.experience_without_rested
    }

    /// Returns the raw group-bonus float word.
    pub const fn group_bonus(self) -> F32Bits {
        self.group_bonus
    }
}
