//! Server faction messages: `SMSG_INITIALIZE_FACTIONS` (S→C, `0x0122`),
//! `SMSG_SET_FACTION_VISIBLE` (S→C, `0x0123`),
//! `SMSG_SET_FACTION_STANDING` (S→C, `0x0124`),
//! `SMSG_SET_FORCED_REACTIONS` (S→C, `0x02A5`), and
//! `SMSG_SET_FACTION_ATWAR` (S→C, `0x0313`).

use std::collections::TryReserveError;

use super::ProgressionError;
use super::types::{
    BaseFactionId, FactionInitialization, FactionStandingEntry, ForcedReaction,
    ReputationListIndex, StandingBits,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::F32Bits;

/// Initial raw faction state (`SMSG_INITIALIZE_FACTIONS`, S→C, opcode `0x0122`).
///
/// Body: u32 count, then count records of u8 flags and u32 standing bits.
/// Native parser has no fixed 128-record wire cap.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInitializeFactions {
    factions: Vec<FactionInitialization>,
}

impl SmsgInitializeFactions {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0122;

    /// Constructs a complete initial faction list.
    pub fn new(factions: Vec<FactionInitialization>) -> Self {
        Self { factions }
    }

    /// Borrows initialization records in wire order.
    #[must_use]
    pub fn factions(&self) -> &[FactionInitialization] {
        &self.factions
    }

    /// Decodes a complete count-driven body after checking record feasibility.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let wire_count = reader.read_u32_le()?;
        let count = usize::try_from(wire_count).map_err(|_| ProgressionError::CountTooLarge {
            field: "factions",
            count: wire_count,
        })?;
        let record_bytes = count
            .checked_mul(5)
            .ok_or(ProgressionError::LengthOverflow {
                field: "faction initialization records",
            })?;
        let available = reader.remaining()?;
        if record_bytes > available {
            return Err(ProgressionError::CountInfeasible {
                field: "factions",
                count: wire_count,
                record_bytes,
                available,
            });
        }

        let mut factions = Vec::new();
        factions
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ProgressionError::Allocation {
                field: "factions",
                source,
            })?;
        for _ in 0..count {
            let flags = reader.read_u8()?;
            let standing = StandingBits::from_bits(reader.read_u32_le()?);
            factions.push(FactionInitialization::new(flags, standing));
        }
        Ok(Self::new(factions))
    }

    /// Returns the exact checked body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, ProgressionError> {
        u32::try_from(self.factions.len()).map_err(|_| ProgressionError::ElementCountTooLarge {
            field: "factions",
            count: self.factions.len(),
        })?;
        let records_len =
            self.factions
                .len()
                .checked_mul(5)
                .ok_or(ProgressionError::LengthOverflow {
                    field: "faction initialization records",
                })?;
        4_usize
            .checked_add(records_len)
            .ok_or(ProgressionError::LengthOverflow {
                field: "SMSG_INITIALIZE_FACTIONS body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked count, size, or output reservation errors; no partial
    /// buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let body_len = self.encoded_body_len()?;
        let count = u32::try_from(self.factions.len()).map_err(|_| {
            ProgressionError::ElementCountTooLarge {
                field: "factions",
                count: self.factions.len(),
            }
        })?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(count)?;
        for faction in &self.factions {
            writer.write_u8(faction.flags())?;
            writer.write_u32_le(faction.standing().bits())?;
        }
        Ok(writer.finish())
    }
}

/// One raw reputation-list index (`SMSG_SET_FACTION_VISIBLE`, S→C, opcode `0x0123`).
///
/// Body: one u32 index; no content-table range is imposed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetFactionVisible {
    reputation_list_index: ReputationListIndex,
}

impl SmsgSetFactionVisible {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0123;

    /// Constructs a visibility notification.
    pub const fn new(reputation_list_index: ReputationListIndex) -> Self {
        Self {
            reputation_list_index,
        }
    }

    /// Returns the raw reputation-list index.
    pub const fn reputation_list_index(self) -> ReputationListIndex {
        self.reputation_list_index
    }

    /// Decodes exactly one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let index = ReputationListIndex::new(reader.read_u32_le()?);
        Ok(Self::new(index))
    }

    /// Returns the exact body length, four bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.reputation_list_index.value())?;
        Ok(writer.finish())
    }
}

/// Counted reputation update (`SMSG_SET_FACTION_STANDING`, S→C, opcode `0x0124`).
///
/// Body: f32 bonus bits, raw u8 rank-change indicator, u32 count, and count
/// eight-byte records of u32 reputation-list index plus u32 standing bits.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetFactionStanding {
    refer_a_friend_bonus: F32Bits,
    any_rank_increased: u8,
    standings: Vec<FactionStandingEntry>,
}

impl SmsgSetFactionStanding {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0124;

    /// Constructs a standing update from raw float bits, rank-indicator octet, and records.
    pub fn new(
        refer_a_friend_bonus: F32Bits,
        any_rank_increased: u8,
        standings: Vec<FactionStandingEntry>,
    ) -> Self {
        Self {
            refer_a_friend_bonus,
            any_rank_increased,
            standings,
        }
    }

    /// Returns the raw recruit-a-friend bonus float word.
    pub const fn refer_a_friend_bonus(&self) -> F32Bits {
        self.refer_a_friend_bonus
    }

    /// Returns the raw rank-increased octet without boolean validation.
    #[must_use]
    pub const fn any_rank_increased_raw(&self) -> u8 {
        self.any_rank_increased
    }

    /// Borrows counted standing records in wire order.
    #[must_use]
    pub fn standings(&self) -> &[FactionStandingEntry] {
        &self.standings
    }

    /// Decodes a complete body after checking count × eight against remaining bytes.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let bonus = F32Bits::from_bits(reader.read_u32_le()?);
        let any_rank_increased = reader.read_u8()?;
        let wire_count = reader.read_u32_le()?;
        let count = usize::try_from(wire_count).map_err(|_| ProgressionError::CountTooLarge {
            field: "faction_standings",
            count: wire_count,
        })?;
        let record_bytes = count
            .checked_mul(8)
            .ok_or(ProgressionError::LengthOverflow {
                field: "faction standing records",
            })?;
        let available = reader.remaining()?;
        if record_bytes > available {
            return Err(ProgressionError::CountInfeasible {
                field: "faction_standings",
                count: wire_count,
                record_bytes,
                available,
            });
        }

        let mut standings = Vec::new();
        standings
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ProgressionError::Allocation {
                field: "faction_standings",
                source,
            })?;
        for _ in 0..count {
            let index = ReputationListIndex::new(reader.read_u32_le()?);
            let standing = StandingBits::from_bits(reader.read_u32_le()?);
            standings.push(FactionStandingEntry::new(index, standing));
        }
        Ok(Self::new(bonus, any_rank_increased, standings))
    }

    /// Returns the exact checked body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, ProgressionError> {
        u32::try_from(self.standings.len()).map_err(|_| {
            ProgressionError::ElementCountTooLarge {
                field: "faction_standings",
                count: self.standings.len(),
            }
        })?;
        let records_len =
            self.standings
                .len()
                .checked_mul(8)
                .ok_or(ProgressionError::LengthOverflow {
                    field: "faction standing records",
                })?;
        9_usize
            .checked_add(records_len)
            .ok_or(ProgressionError::LengthOverflow {
                field: "SMSG_SET_FACTION_STANDING body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked count, size, or output reservation errors; no partial
    /// buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let body_len = self.encoded_body_len()?;
        let count = u32::try_from(self.standings.len()).map_err(|_| {
            ProgressionError::ElementCountTooLarge {
                field: "faction_standings",
                count: self.standings.len(),
            }
        })?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.refer_a_friend_bonus.bits())?;
        writer.write_u8(self.any_rank_increased)?;
        writer.write_u32_le(count)?;
        for entry in &self.standings {
            writer.write_u32_le(entry.reputation_list_index().value())?;
            writer.write_u32_le(entry.standing().bits())?;
        }
        Ok(writer.finish())
    }
}

/// Counted base-faction reactions (`SMSG_SET_FORCED_REACTIONS`, S→C, opcode `0x02A5`).
///
/// Body: u32 count, then count eight-byte records of u32 base `Faction.dbc` ID
/// and raw u32 reputation rank.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetForcedReactions {
    reactions: Vec<ForcedReaction>,
}

impl SmsgSetForcedReactions {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02A5;

    /// Constructs a complete forced-reaction list.
    pub fn new(reactions: Vec<ForcedReaction>) -> Self {
        Self { reactions }
    }

    /// Borrows reactions in wire order.
    #[must_use]
    pub fn reactions(&self) -> &[ForcedReaction] {
        &self.reactions
    }

    /// Decodes a complete body after checking count × eight against remaining bytes.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let wire_count = reader.read_u32_le()?;
        let count = usize::try_from(wire_count).map_err(|_| ProgressionError::CountTooLarge {
            field: "reactions",
            count: wire_count,
        })?;
        let record_bytes = count
            .checked_mul(8)
            .ok_or(ProgressionError::LengthOverflow {
                field: "forced reaction records",
            })?;
        let available = reader.remaining()?;
        if record_bytes > available {
            return Err(ProgressionError::CountInfeasible {
                field: "reactions",
                count: wire_count,
                record_bytes,
                available,
            });
        }

        let mut reactions = Vec::new();
        reactions
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ProgressionError::Allocation {
                field: "reactions",
                source,
            })?;
        for _ in 0..count {
            let faction_id = BaseFactionId::new(reader.read_u32_le()?);
            let rank = reader.read_u32_le()?;
            reactions.push(ForcedReaction::new(faction_id, rank));
        }
        Ok(Self::new(reactions))
    }

    /// Returns the exact checked body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, ProgressionError> {
        u32::try_from(self.reactions.len()).map_err(|_| {
            ProgressionError::ElementCountTooLarge {
                field: "reactions",
                count: self.reactions.len(),
            }
        })?;
        let records_len =
            self.reactions
                .len()
                .checked_mul(8)
                .ok_or(ProgressionError::LengthOverflow {
                    field: "forced reaction records",
                })?;
        4_usize
            .checked_add(records_len)
            .ok_or(ProgressionError::LengthOverflow {
                field: "SMSG_SET_FORCED_REACTIONS body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked count, size, or output reservation errors; no partial
    /// buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let body_len = self.encoded_body_len()?;
        let count = u32::try_from(self.reactions.len()).map_err(|_| {
            ProgressionError::ElementCountTooLarge {
                field: "reactions",
                count: self.reactions.len(),
            }
        })?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(count)?;
        for reaction in &self.reactions {
            writer.write_u32_le(reaction.faction_id().value())?;
            writer.write_u32_le(reaction.reputation_rank())?;
        }
        Ok(writer.finish())
    }
}

/// Raw at-war state update (`SMSG_SET_FACTION_ATWAR`, S→C, opcode `0x0313`).
///
/// Body: u32 reputation-list index and raw u8 state bits. Native receiver tests
/// bit `0x02`; all other bits remain preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetFactionAtwar {
    reputation_list_index: ReputationListIndex,
    state_bits: u8,
}

impl SmsgSetFactionAtwar {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0313;

    /// Constructs a raw state update.
    pub const fn new(reputation_list_index: ReputationListIndex, state_bits: u8) -> Self {
        Self {
            reputation_list_index,
            state_bits,
        }
    }

    /// Returns the raw reputation-list index.
    pub const fn reputation_list_index(self) -> ReputationListIndex {
        self.reputation_list_index
    }

    /// Returns every raw state-bit octet.
    #[must_use]
    pub const fn state_bits(self) -> u8 {
        self.state_bits
    }

    /// Decodes exactly one complete five-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let index = ReputationListIndex::new(reader.read_u32_le()?);
        let state_bits = reader.read_u8()?;
        Ok(Self::new(index, state_bits))
    }

    /// Returns the exact body length, five bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        5
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.reputation_list_index.value())?;
        writer.write_u8(self.state_bits)?;
        Ok(writer.finish())
    }
}
