//! Wire messages: `SMSG_INIT_WORLD_STATES` (`0x02C2`) and
//! `SMSG_UPDATE_WORLD_STATE` (`0x02C3`), both S→C.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::PrimitiveError;

/// Raw world-state identifier/value pair, each encoded as a little-endian `u32`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct WorldState {
    /// World-state identifier, preserving every representable value.
    pub state: u32,
    /// State value, preserving every representable value.
    pub value: u32,
}

/// Lossless world map identifier from `SMSG_INIT_WORLD_STATES`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct WorldMapId(u32);

impl WorldMapId {
    /// Constructs a map identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw map identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Lossless area identifier used for zone and sub-area words.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct WorldAreaId(u32);

impl WorldAreaId {
    /// Constructs an area identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw area identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Full world-state snapshot (`SMSG_INIT_WORLD_STATES`, S→C, `0x02C2`).
///
/// Body order: map, zone, area (`u32` each); state count (`u16`); then that
/// many state/value pairs (`u32` each). The vector is private because its
/// encoded count is a coupled `u16` field.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInitWorldStates {
    /// Map identifier; no client map-catalog validation is performed.
    pub map_id: WorldMapId,
    /// Zone identifier from the second native location word.
    pub zone_id: WorldAreaId,
    /// Sub-area identifier from the third native location word.
    pub sub_area_id: WorldAreaId,
    states: Vec<WorldState>,
}

impl SmsgInitWorldStates {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02C2;

    /// Constructs a snapshot after checking the native `u16` state-count width.
    ///
    /// # Errors
    /// Returns [`PresentationError::CountOverflow`] if `states` exceeds 65,535
    /// entries. The vector is consumed on both success and failure.
    pub fn try_new(
        map_id: WorldMapId,
        zone_id: WorldAreaId,
        sub_area_id: WorldAreaId,
        states: Vec<WorldState>,
    ) -> Result<Self, PresentationError> {
        u16::try_from(states.len()).map_err(|_| PresentationError::CountOverflow {
            field: "world-state entries",
            actual: states.len(),
            maximum: u64::from(u16::MAX),
        })?;
        Ok(Self {
            map_id,
            zone_id,
            sub_area_id,
            states,
        })
    }

    /// Borrows state/value entries in wire order.
    #[must_use]
    pub fn states(&self) -> &[WorldState] {
        &self.states
    }

    /// Decodes a complete counted snapshot, checking count feasibility before
    /// reserving storage or iterating.
    ///
    /// # Errors
    /// Returns typed read, count, or allocation errors for malformed input.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        let map_id = WorldMapId::new(reader.read_u32_le()?);
        let zone_id = WorldAreaId::new(reader.read_u32_le()?);
        let sub_area_id = WorldAreaId::new(reader.read_u32_le()?);
        let count = reader.read_u16_le()?;
        let count_usize = usize::from(count);
        reader.require_count_fits(count_usize, 8, 0)?;

        let mut states = Vec::new();
        states
            .try_reserve_exact(count_usize)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            states.push(WorldState {
                state: reader.read_u32_le()?,
                value: reader.read_u32_le()?,
            });
        }
        Ok(Self {
            map_id,
            zone_id,
            sub_area_id,
            states,
        })
    }

    /// Returns exact encoded body length, including two-byte count and records.
    ///
    /// # Errors
    /// Returns a checked-size error if arithmetic cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        let records_len =
            self.states
                .len()
                .checked_mul(8)
                .ok_or(PrimitiveError::LengthOverflow {
                    field: "world-state records",
                })?;
        14_usize
            .checked_add(records_len)
            .ok_or(PrimitiveError::LengthOverflow {
                field: "world-state body",
            })
            .map_err(PresentationError::from)
    }

    /// Encodes the snapshot with a count derived from its validated vector.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or writer errors without exposing
    /// partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let count =
            u16::try_from(self.states.len()).map_err(|_| PresentationError::CountOverflow {
                field: "world-state entries",
                actual: self.states.len(),
                maximum: u64::from(u16::MAX),
            })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.map_id.value())?;
        writer.write_u32_le(self.zone_id.value())?;
        writer.write_u32_le(self.sub_area_id.value())?;
        writer.write_u16_le(count)?;
        for state in &self.states {
            writer.write_u32_le(state.state)?;
            writer.write_u32_le(state.value)?;
        }
        Ok(writer.finish())
    }
}

/// Single world-state change (`SMSG_UPDATE_WORLD_STATE`, S→C, `0x02C3`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUpdateWorldState {
    /// Raw state/value pair.
    pub world_state: WorldState,
}

impl SmsgUpdateWorldState {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02C3;

    /// Decodes exactly one state/value pair.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        Ok(Self {
            world_state: WorldState {
                state: reader.read_u32_le()?,
                value: reader.read_u32_le()?,
            },
        })
    }

    /// Returns exact eight-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(8)
    }

    /// Encodes the raw state/value pair little-endian.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.world_state.state)?;
        writer.write_u32_le(self.world_state.value)?;
        Ok(writer.finish())
    }
}
