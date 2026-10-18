//! Wire message `CMSG_UPDATE_MISSILE_TRAJECTORY` (C→S, opcode `0x0462`).

use super::cast_request::CastMovementUpdate;
use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, Vector3};
use crate::world::movement::info::MovementInfo;

/// Constructor fields for `CMSG_UPDATE_MISSILE_TRAJECTORY`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUpdateMissileTrajectoryFields {
    /// Full caster GUID.
    pub caster: Guid,
    /// Raw spell identifier.
    pub spell_id: SpellId,
    /// Elevation float bits.
    pub elevation: F32Bits,
    /// Speed float bits.
    pub speed: F32Bits,
    /// Source-position float words.
    pub source: Vector3,
    /// Destination-position float words.
    pub destination: Vector3,
    /// Raw zero/nonzero movement selector, retained exactly.
    pub movement_selector: u8,
    /// Conditional movement trailer; present iff selector is nonzero.
    pub movement: Option<CastMovementUpdate>,
}

/// Client missile-trajectory update (`CMSG_UPDATE_MISSILE_TRAJECTORY`, C→S).
///
/// Body: full caster GUID u64; spell ID u32; elevation, speed, source xyz, and
/// destination xyz as eight f32 words; raw movement selector u8; any nonzero
/// selector adds movement opcode u32, packed mover GUID, and `MovementInfo`.
/// Zero adds no tail. Raw selector is retained for lossless re-encoding.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUpdateMissileTrajectory {
    caster: Guid,
    spell_id: SpellId,
    elevation: F32Bits,
    speed: F32Bits,
    source: Vector3,
    destination: Vector3,
    movement_selector: u8,
    movement: Option<CastMovementUpdate>,
}

impl CmsgUpdateMissileTrajectory {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0462;

    /// Constructs trajectory body while preserving selector and float bits.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when selector zero/nonzero disagrees
    /// with movement-payload absence/presence.
    pub fn try_new(fields: CmsgUpdateMissileTrajectoryFields) -> Result<Self, SpellCastError> {
        let CmsgUpdateMissileTrajectoryFields {
            caster,
            spell_id,
            elevation,
            speed,
            source,
            destination,
            movement_selector,
            movement,
        } = fields;
        let selected = movement_selector != 0;
        if selected != movement.is_some() {
            return Err(SpellCastError::ConditionalFieldMismatch {
                field: "missile trajectory movement",
                selector: u32::from(movement_selector),
                expected: selected,
                present: movement.is_some(),
            });
        }
        Ok(Self {
            caster,
            spell_id,
            elevation,
            speed,
            source,
            destination,
            movement_selector,
            movement,
        })
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns semantic spell ID without catalog validation.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns elevation float bits.
    pub const fn elevation(self) -> F32Bits {
        self.elevation
    }

    /// Returns speed float bits.
    pub const fn speed(self) -> F32Bits {
        self.speed
    }

    /// Returns source position.
    pub const fn source(self) -> Vector3 {
        self.source
    }

    /// Returns destination position.
    pub const fn destination(self) -> Vector3 {
        self.destination
    }

    /// Returns raw movement selector byte.
    #[must_use]
    pub const fn movement_selector(self) -> u8 {
        self.movement_selector
    }

    /// Returns optional movement update.
    #[must_use]
    pub const fn movement(self) -> Option<CastMovementUpdate> {
        self.movement
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation, nested movement errors, or trailing-byte
    /// failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let caster = Guid::read_full(&mut reader)?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let elevation = F32Bits::from_bits(reader.read_u32_le()?);
        let speed = F32Bits::from_bits(reader.read_u32_le()?);
        let source = read_vector3(&mut reader)?;
        let destination = read_vector3(&mut reader)?;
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
        reader.finish()?;
        Self::try_new(CmsgUpdateMissileTrajectoryFields {
            caster,
            spell_id,
            elevation,
            speed,
            source,
            destination,
            movement_selector,
            movement,
        })
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns checked-size error if movement payload length overflows.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        let base = 45_usize;
        match self.movement {
            None => Ok(base),
            Some(movement) => base
                .checked_add(4)
                .and_then(|length| length.checked_add(movement.mover().encoded_packed_len()))
                .and_then(|length| length.checked_add(movement.info().encoded_len()))
                .ok_or(SpellCastError::LengthOverflow {
                    field: "missile trajectory body",
                }),
        }
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns packed-GUID, movement, size, or output-buffer errors; no partial
    /// buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.caster.value())?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u32_le(self.elevation.bits())?;
        writer.write_u32_le(self.speed.bits())?;
        write_vector3(&mut writer, self.source)?;
        write_vector3(&mut writer, self.destination)?;
        writer.write_u8(self.movement_selector)?;
        if let Some(movement) = self.movement {
            writer.write_u32_le(movement.opcode())?;
            movement.mover().write_packed(&mut writer)?;
            movement.info().write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn read_vector3(reader: &mut Reader<'_>) -> Result<Vector3, SpellCastError> {
    Ok(Vector3::new([
        F32Bits::from_bits(reader.read_u32_le()?),
        F32Bits::from_bits(reader.read_u32_le()?),
        F32Bits::from_bits(reader.read_u32_le()?),
    ]))
}

fn write_vector3(writer: &mut Writer, vector: Vector3) -> Result<(), SpellCastError> {
    for component in vector.components() {
        writer.write_u32_le(component.bits())?;
    }
    Ok(())
}
