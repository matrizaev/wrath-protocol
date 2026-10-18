//! Wire message `CMSG_PET_CAST_SPELL` (C→S, opcode `0x01F0`).

use super::cast_request::{CastMovementUpdate, CastTrajectory};
use super::targets::SpellCastTargets;
use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::movement::info::MovementInfo;

/// Client pet spell-cast request (`CMSG_PET_CAST_SPELL`, C→S).
///
/// Body: full pet GUID, cast counter u8, spell ID u32, raw cast flags u8,
/// shared targets, then optional trajectory selected by flag bit `0x02`.
/// Trajectory contains elevation/speed f32 words and a raw movement selector;
/// zero means no movement, and any nonzero value adds movement opcode u32,
/// packed mover GUID, and `MovementInfo`. The selector is retained exactly.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetCastSpell {
    pet: Guid,
    cast_count: u8,
    spell_id: SpellId,
    cast_flags: u8,
    targets: SpellCastTargets,
    trajectory: Option<CastTrajectory>,
}

impl CmsgPetCastSpell {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01F0;
    /// Cast-flags bit selecting trajectory fields.
    pub const EXTRA_FLAG: u8 = 0x02;

    /// Constructs request while enforcing trajectory-flag consistency.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when flag bit `0x02` and trajectory
    /// presence disagree.
    pub fn try_new(
        pet: Guid,
        cast_count: u8,
        spell_id: SpellId,
        cast_flags: u8,
        targets: SpellCastTargets,
        trajectory: Option<CastTrajectory>,
    ) -> Result<Self, SpellCastError> {
        let selected = cast_flags & Self::EXTRA_FLAG != 0;
        if selected != trajectory.is_some() {
            return Err(SpellCastError::ConditionalFieldMismatch {
                field: "pet trajectory",
                selector: u32::from(cast_flags),
                expected: selected,
                present: trajectory.is_some(),
            });
        }
        Ok(Self {
            pet,
            cast_count,
            spell_id,
            cast_flags,
            targets,
            trajectory,
        })
    }

    /// Returns pet GUID.
    pub const fn pet(self) -> Guid {
        self.pet
    }

    /// Returns raw cast counter.
    #[must_use]
    pub const fn cast_count(self) -> u8 {
        self.cast_count
    }

    /// Returns spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns all raw cast-flag bits.
    #[must_use]
    pub const fn cast_flags(self) -> u8 {
        self.cast_flags
    }

    /// Returns shared targets.
    pub const fn targets(self) -> SpellCastTargets {
        self.targets
    }

    /// Returns optional trajectory.
    #[must_use]
    pub const fn trajectory(self) -> Option<CastTrajectory> {
        self.trajectory
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation or nested target/movement errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let pet = Guid::read_full(&mut reader)?;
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
        Self::try_new(pet, cast_count, spell_id, cast_flags, targets, trajectory)
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns target or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        let mut length = 14_usize.checked_add(self.targets.encoded_len()?).ok_or(
            SpellCastError::LengthOverflow {
                field: "pet cast targets",
            },
        )?;
        if let Some(trajectory) = self.trajectory {
            length = length
                .checked_add(9)
                .ok_or(SpellCastError::LengthOverflow {
                    field: "pet cast trajectory",
                })?;
            if let Some(movement) = trajectory.movement() {
                let movement_len = 4_usize
                    .checked_add(movement.mover().encoded_packed_len())
                    .and_then(|value| value.checked_add(movement.info().encoded_len()))
                    .ok_or(SpellCastError::LengthOverflow {
                        field: "pet cast movement payload",
                    })?;
                length =
                    length
                        .checked_add(movement_len)
                        .ok_or(SpellCastError::LengthOverflow {
                            field: "pet cast movement length",
                        })?;
            }
        }
        Ok(length)
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns size, packed-GUID, movement, or output allocation failures; no
    /// partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u8(self.cast_count)?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u8(self.cast_flags)?;
        self.targets.write(&mut writer)?;
        if let Some(trajectory) = self.trajectory {
            writer.write_u32_le(trajectory.elevation().bits())?;
            writer.write_u32_le(trajectory.speed().bits())?;
            writer.write_u8(trajectory.movement_selector())?;
            if let Some(movement) = trajectory.movement() {
                writer.write_u32_le(movement.opcode())?;
                movement.mover().write_packed(&mut writer)?;
                movement.info().write(&mut writer)?;
            }
        }
        Ok(writer.finish())
    }
}
