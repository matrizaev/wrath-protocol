//! Wire message `CMSG_CAST_SPELL` (C→S, opcode `0x012E`).

use super::targets::SpellCastTargets;
use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::movement::info::MovementInfo;

/// Optional trajectory and embedded movement update selected by cast flag `0x02`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CastTrajectory {
    elevation: F32Bits,
    speed: F32Bits,
    movement_selector: u8,
    movement: Option<CastMovementUpdate>,
}

impl CastTrajectory {
    /// Constructs trajectory values without float normalization and with
    /// canonical movement selector `0` or `1`.
    pub const fn new(
        elevation: F32Bits,
        speed: F32Bits,
        movement: Option<CastMovementUpdate>,
    ) -> Self {
        Self {
            elevation,
            speed,
            movement_selector: if movement.is_some() { 1 } else { 0 },
            movement,
        }
    }

    /// Constructs trajectory values while retaining raw zero/nonzero selector.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when selector zero/nonzero disagrees
    /// with movement-payload absence/presence.
    pub fn try_new_with_selector(
        elevation: F32Bits,
        speed: F32Bits,
        movement_selector: u8,
        movement: Option<CastMovementUpdate>,
    ) -> Result<Self, SpellCastError> {
        let selected = movement_selector != 0;
        if selected != movement.is_some() {
            return Err(SpellCastError::ConditionalFieldMismatch {
                field: "cast movement data",
                selector: u32::from(movement_selector),
                expected: selected,
                present: movement.is_some(),
            });
        }
        Ok(Self {
            elevation,
            speed,
            movement_selector,
            movement,
        })
    }

    /// Returns the raw elevation float word.
    pub const fn elevation(self) -> F32Bits {
        self.elevation
    }

    /// Returns the raw speed float word.
    pub const fn speed(self) -> F32Bits {
        self.speed
    }

    /// Returns the raw movement selector octet.
    #[must_use]
    pub const fn movement_selector(self) -> u8 {
        self.movement_selector
    }

    /// Returns the optional client movement update.
    #[must_use]
    pub const fn movement(self) -> Option<CastMovementUpdate> {
        self.movement
    }
}

/// Movement payload selected by the trajectory movement-present octet.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CastMovementUpdate {
    opcode: u32,
    mover: Guid,
    info: MovementInfo,
}

impl CastMovementUpdate {
    /// Constructs movement data while preserving opcode and GUID values.
    pub const fn new(opcode: u32, mover: Guid, info: MovementInfo) -> Self {
        Self {
            opcode,
            mover,
            info,
        }
    }

    /// Returns the raw movement opcode.
    #[must_use]
    pub const fn opcode(self) -> u32 {
        self.opcode
    }

    /// Returns the mover GUID.
    pub const fn mover(self) -> Guid {
        self.mover
    }

    /// Returns the validated shared movement record.
    pub const fn info(self) -> MovementInfo {
        self.info
    }
}

/// Client spell-cast request (`CMSG_CAST_SPELL`, C→S, opcode `0x012E`).
///
/// Body starts with cast count u8, spell ID u32, cast flags u8, then shared
/// targets. Flag bit `0x02` adds elevation/speed f32 words and a movement-data
/// selector u8; zero means no tail, any nonzero value adds opcode u32, packed
/// GUID, and `MovementInfo`. The selector is retained exactly. Target STRING bit
/// adds a fixed 128-byte raw buffer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCastSpell {
    cast_count: u8,
    spell_id: SpellId,
    cast_flags: u8,
    targets: SpellCastTargets,
    trajectory: Option<CastTrajectory>,
}

impl CmsgCastSpell {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x012E;
    /// Native trajectory selector bit in the raw cast-flags byte.
    pub const EXTRA_FLAG: u8 = 0x02;

    /// Constructs a request while enforcing flag-selected trajectory presence.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when flag bit `0x02` and trajectory
    /// presence disagree.
    pub fn try_new(
        cast_count: u8,
        spell_id: SpellId,
        cast_flags: u8,
        targets: SpellCastTargets,
        trajectory: Option<CastTrajectory>,
    ) -> Result<Self, SpellCastError> {
        let selected = cast_flags & Self::EXTRA_FLAG != 0;
        if selected != trajectory.is_some() {
            return Err(SpellCastError::ConditionalFieldMismatch {
                field: "trajectory",
                selector: u32::from(cast_flags),
                expected: selected,
                present: trajectory.is_some(),
            });
        }
        Ok(Self {
            cast_count,
            spell_id,
            cast_flags,
            targets,
            trajectory,
        })
    }

    /// Returns the raw cast counter.
    #[must_use]
    pub const fn cast_count(self) -> u8 {
        self.cast_count
    }

    /// Returns the spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns every raw cast-flags bit.
    #[must_use]
    pub const fn cast_flags(self) -> u8 {
        self.cast_flags
    }

    /// Returns shared spell targets.
    pub const fn targets(self) -> SpellCastTargets {
        self.targets
    }

    /// Returns optional trajectory data.
    #[must_use]
    pub const fn trajectory(self) -> Option<CastTrajectory> {
        self.trajectory
    }

    /// Decodes exactly one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation or nested movement errors. Failed decoding
    /// exposes no partial message.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let cast_count = reader.read_u8()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let cast_flags = reader.read_u8()?;
        let targets = SpellCastTargets::read(&mut reader)?;
        let trajectory = if cast_flags & Self::EXTRA_FLAG != 0 {
            let elevation = F32Bits::from_bits(reader.read_u32_le()?);
            let speed = F32Bits::from_bits(reader.read_u32_le()?);
            let movement_selector = reader.read_u8()?;
            let movement = if movement_selector == 0 {
                None
            } else {
                Some(CastMovementUpdate::new(
                    reader.read_u32_le()?,
                    Guid::read_packed(&mut reader)?,
                    MovementInfo::read(&mut reader)?,
                ))
            };
            Some(CastTrajectory::try_new_with_selector(
                elevation,
                speed,
                movement_selector,
                movement,
            )?)
        } else {
            None
        };
        reader.finish()?;
        Self::try_new(cast_count, spell_id, cast_flags, targets, trajectory)
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns target or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        let mut length = checked_add(6, self.targets.encoded_len()?, "cast request targets")?;
        if let Some(trajectory) = self.trajectory {
            length = checked_add(length, 9, "cast trajectory")?;
            if let Some(movement) = trajectory.movement {
                let movement_len = checked_add(
                    checked_add(4, movement.mover.encoded_packed_len(), "cast mover GUID")?,
                    movement.info.encoded_len(),
                    "cast movement info",
                )?;
                length = checked_add(length, movement_len, "cast movement payload")?;
            }
        }
        Ok(length)
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns size, packed-GUID, movement, or output allocation failures; no
    /// partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.cast_count)?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u8(self.cast_flags)?;
        self.targets.write(&mut writer)?;
        if let Some(trajectory) = self.trajectory {
            writer.write_u32_le(trajectory.elevation.bits())?;
            writer.write_u32_le(trajectory.speed.bits())?;
            writer.write_u8(trajectory.movement_selector)?;
            if let Some(movement) = trajectory.movement {
                writer.write_u32_le(movement.opcode)?;
                movement.mover.write_packed(&mut writer)?;
                movement.info.write(&mut writer)?;
            }
        }
        Ok(writer.finish())
    }
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, SpellCastError> {
    total
        .checked_add(amount)
        .ok_or(SpellCastError::LengthOverflow { field })
}
