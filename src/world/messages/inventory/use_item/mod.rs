//! Wire message `CMSG_USE_ITEM` (C→S, opcode `0x00AB`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::messages::spell_cast::{
    CastMovementUpdate, CastTrajectory, SpellCastError, SpellCastTargets, SpellId,
};
use crate::world::movement::info::MovementInfo;

/// Fields supplied when constructing [`CmsgUseItem`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUseItemFields {
    /// Raw bag-index octet.
    pub bag_index: u8,
    /// Raw bag-slot octet.
    pub bag_slot: u8,
    /// Raw cast counter.
    pub cast_count: u8,
    /// Lossless spell identifier.
    pub spell_id: SpellId,
    /// Full item GUID.
    pub item_guid: Guid,
    /// Raw glyph-index word.
    pub glyph_index: u32,
    /// Raw cast-flags byte; unknown bits remain preserved.
    pub cast_flags: u8,
    /// Shared spell targets.
    pub targets: SpellCastTargets,
    /// Bit-`0x02`-selected trajectory data.
    pub trajectory: Option<CastTrajectory>,
}

/// Client item-use request (`0x00AB`).
///
/// Body order: bag index, bag slot, cast count (three u8s); spell ID u32; full
/// item GUID; glyph index u32; raw cast-flags u8; shared spell targets; then,
/// when flag bit `0x02` is set, elevation/speed f32 words and a movement
/// selector u8. Zero selector ends body; any nonzero selector adds opcode u32,
/// packed mover GUID, and shared `MovementInfo`. Targets precede trajectory.
/// Unknown cast-flag bits, movement-selector octets, and nested opcodes remain
/// lossless. This layout follows native `SendCast`; `wow_messages`' 3.3.5
/// spell-index byte and trajectory-before-targets order are not used.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUseItem {
    bag_index: u8,
    bag_slot: u8,
    cast_count: u8,
    spell_id: SpellId,
    item_guid: Guid,
    glyph_index: u32,
    cast_flags: u8,
    targets: SpellCastTargets,
    trajectory: Option<CastTrajectory>,
}

impl CmsgUseItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x00AB;
    /// Raw cast-flags bit selecting trajectory and embedded movement fields.
    pub const TRAJECTORY_FLAG: u8 = 0x02;

    /// Constructs a request while enforcing flag-selected trajectory presence.
    ///
    /// Cast flags remain a raw bitmask; unknown bits are retained. Bit `0x02`
    /// selects the trajectory fields, while each trajectory's movement octet
    /// retains its raw zero/nonzero value.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when bit `0x02` and trajectory
    /// presence disagree.
    pub fn try_new(fields: CmsgUseItemFields) -> Result<Self, InventoryError> {
        let selected = fields.cast_flags & Self::TRAJECTORY_FLAG != 0;
        if selected != fields.trajectory.is_some() {
            return Err(InventoryError::ConditionalFieldMismatch {
                field: "trajectory",
                selector: fields.cast_flags,
                expected: selected,
                present: fields.trajectory.is_some(),
            });
        }
        Ok(Self {
            bag_index: fields.bag_index,
            bag_slot: fields.bag_slot,
            cast_count: fields.cast_count,
            spell_id: fields.spell_id,
            item_guid: fields.item_guid,
            glyph_index: fields.glyph_index,
            cast_flags: fields.cast_flags,
            targets: fields.targets,
            trajectory: fields.trajectory,
        })
    }

    /// Returns the raw bag-index octet.
    #[must_use]
    pub const fn bag_index(self) -> u8 {
        self.bag_index
    }

    /// Returns the raw bag-slot octet.
    #[must_use]
    pub const fn bag_slot(self) -> u8 {
        self.bag_slot
    }

    /// Returns the raw cast counter.
    #[must_use]
    pub const fn cast_count(self) -> u8 {
        self.cast_count
    }

    /// Returns the lossless spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns the full item GUID.
    pub const fn item_guid(self) -> Guid {
        self.item_guid
    }

    /// Returns the raw glyph-index word.
    #[must_use]
    pub const fn glyph_index(self) -> u32 {
        self.glyph_index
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

    /// Returns the optional bit-`0x02` trajectory data.
    #[must_use]
    pub const fn trajectory(self) -> Option<CastTrajectory> {
        self.trajectory
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, target, movement, or selector
    /// errors. Failure exposes no partial message.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let bag_index = reader.read_u8()?;
        let bag_slot = reader.read_u8()?;
        let cast_count = reader.read_u8()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let item_guid = Guid::read_full(&mut reader)?;
        let glyph_index = reader.read_u32_le()?;
        let cast_flags = reader.read_u8()?;
        let targets = SpellCastTargets::read(&mut reader)?;
        let trajectory = if cast_flags & Self::TRAJECTORY_FLAG != 0 {
            let elevation = F32Bits::from_bits(reader.read_u32_le()?);
            let speed = F32Bits::from_bits(reader.read_u32_le()?);
            let movement_selector = reader.read_u8()?;
            let movement = if movement_selector == 0 {
                None
            } else {
                Some(CastMovementUpdate::new(
                    reader.read_u32_le()?,
                    Guid::read_packed(&mut reader)?,
                    MovementInfo::read(&mut reader).map_err(SpellCastError::from)?,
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
        Self::try_new(CmsgUseItemFields {
            bag_index,
            bag_slot,
            cast_count,
            spell_id,
            item_guid,
            glyph_index,
            cast_flags,
            targets,
            trajectory,
        })
    }

    /// Returns exact complete-body size using checked arithmetic.
    ///
    /// # Errors
    /// Returns nested target errors or checked-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        let mut length = 20_usize;
        length = length.checked_add(self.targets.encoded_len()?).ok_or(
            InventoryError::LengthOverflow {
                field: "item-use targets",
            },
        )?;
        if let Some(trajectory) = self.trajectory {
            length = length
                .checked_add(9)
                .ok_or(InventoryError::LengthOverflow {
                    field: "item-use trajectory",
                })?;
            if let Some(movement) = trajectory.movement() {
                length = length
                    .checked_add(4)
                    .and_then(|size| size.checked_add(movement.mover().encoded_packed_len()))
                    .and_then(|size| size.checked_add(movement.info().encoded_len()))
                    .ok_or(InventoryError::LengthOverflow {
                        field: "item-use movement",
                    })?;
            }
        }
        Ok(length)
    }

    /// Encodes into privately reserved output. Failure exposes no partial bytes.
    ///
    /// # Errors
    /// Returns typed size, allocation, write, target, or movement failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.bag_index)?;
        writer.write_u8(self.bag_slot)?;
        writer.write_u8(self.cast_count)?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u64_le(self.item_guid.value())?;
        writer.write_u32_le(self.glyph_index)?;
        writer.write_u8(self.cast_flags)?;
        self.targets.write(&mut writer)?;
        if let Some(trajectory) = self.trajectory {
            writer.write_u32_le(trajectory.elevation().bits())?;
            writer.write_u32_le(trajectory.speed().bits())?;
            writer.write_u8(trajectory.movement_selector())?;
            if let Some(movement) = trajectory.movement() {
                writer.write_u32_le(movement.opcode())?;
                movement.mover().write_packed(&mut writer)?;
                movement
                    .info()
                    .write(&mut writer)
                    .map_err(SpellCastError::from)?;
            }
        }
        Ok(writer.finish())
    }
}
