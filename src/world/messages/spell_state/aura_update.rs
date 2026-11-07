//! Shared aura records and `SMSG_AURA_UPDATE_ALL` body codec (opcode `0x0495`).

use std::collections::TryReserveError;

use super::SpellStateError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Raw flags on an active aura update.
///
/// Bit `0x08` is named `NOT_CASTER` by `wow_messages`, but native and
/// `AzerothCore` use its inverse to select the packed caster GUID: the GUID is
/// present when this bit is clear. Unknown and coexisting bits are retained.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuraUpdateFlags(u8);

impl AuraUpdateFlags {
    /// Native `NOT_CASTER` selector; set means caster GUID omitted.
    pub const NOT_CASTER: u8 = 0x08;
    /// Native duration selector.
    pub const DURATION: u8 = 0x20;

    /// Constructs a raw flag byte without filtering unknown bits.
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    /// Returns every raw flag bit.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Returns whether the native record includes packed caster GUID.
    #[must_use]
    pub const fn includes_caster(self) -> bool {
        self.0 & Self::NOT_CASTER == 0
    }

    /// Returns whether native record includes duration and time-left words.
    #[must_use]
    pub const fn includes_duration(self) -> bool {
        self.0 & Self::DURATION != 0
    }
}

/// Raw total-duration and remaining-time words selected by aura flag `0x20`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuraDuration {
    duration: u32,
    time_left: u32,
}

impl AuraDuration {
    /// Constructs duration words without timer policy or signed conversion.
    pub const fn new(duration: u32, time_left: u32) -> Self {
        Self {
            duration,
            time_left,
        }
    }

    /// Returns the raw duration word.
    #[must_use]
    pub const fn duration(self) -> u32 {
        self.duration
    }

    /// Returns the raw time-left word.
    #[must_use]
    pub const fn time_left(self) -> u32 {
        self.time_left
    }
}

/// Fields following slot and nonzero spell ID in an active aura update.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuraUpdateFields {
    spell_id: u32,
    flags: AuraUpdateFlags,
    level: u8,
    stack_count: u8,
    caster: Option<Guid>,
    duration: Option<AuraDuration>,
}

impl AuraUpdateFields {
    /// Constructs active fields and validates flag-selected fields.
    ///
    /// # Errors
    /// Returns `ZeroActiveAuraSpell` for spell ID zero, or
    /// `ConditionalFieldMismatch` when caster/duration presence disagrees with
    /// native selectors.
    pub fn try_new(
        spell_id: u32,
        flags: AuraUpdateFlags,
        level: u8,
        stack_count: u8,
        caster: Option<Guid>,
        duration: Option<AuraDuration>,
    ) -> Result<Self, SpellStateError> {
        if spell_id == 0 {
            return Err(SpellStateError::ZeroActiveAuraSpell);
        }
        for (field, expected, present) in [
            ("caster", flags.includes_caster(), caster.is_some()),
            ("duration", flags.includes_duration(), duration.is_some()),
        ] {
            if expected != present {
                return Err(SpellStateError::ConditionalFieldMismatch {
                    field,
                    selector: u32::from(flags.bits()),
                    expected,
                    present,
                });
            }
        }
        Ok(Self {
            spell_id,
            flags,
            level,
            stack_count,
            caster,
            duration,
        })
    }

    /// Returns the raw nonzero spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns every raw aura flag bit.
    pub const fn flags(self) -> AuraUpdateFlags {
        self.flags
    }

    /// Returns the raw aura level byte.
    #[must_use]
    pub const fn level(self) -> u8 {
        self.level
    }

    /// Returns the raw stack-count byte, including zero.
    #[must_use]
    pub const fn stack_count(self) -> u8 {
        self.stack_count
    }

    /// Returns the packed caster GUID when native flags select it.
    #[must_use]
    pub const fn caster(self) -> Option<Guid> {
        self.caster
    }

    /// Returns raw duration words when native flags select them.
    #[must_use]
    pub const fn duration(self) -> Option<AuraDuration> {
        self.duration
    }
}

/// One removal or active record in `SMSG_AURA_UPDATE_ALL`.
///
/// A removal is exactly visual slot u8 followed by spell ID u32 zero. An active
/// record has nonzero spell ID, flags, level and stack bytes, plus selector-
/// determined optional caster/duration fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuraUpdate {
    visual_slot: u8,
    kind: AuraUpdateKind,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum AuraUpdateKind {
    Removed,
    Active(AuraUpdateFields),
}

impl AuraUpdate {
    /// Constructs the five-byte removal record for one visual slot.
    pub const fn removed(visual_slot: u8) -> Self {
        Self {
            visual_slot,
            kind: AuraUpdateKind::Removed,
        }
    }

    /// Constructs an active update from validated nonzero-spell fields.
    pub const fn active(visual_slot: u8, fields: AuraUpdateFields) -> Self {
        Self {
            visual_slot,
            kind: AuraUpdateKind::Active(fields),
        }
    }

    /// Returns the raw visual slot byte.
    #[must_use]
    pub const fn visual_slot(self) -> u8 {
        self.visual_slot
    }

    /// Returns `None` for removal, otherwise the raw active spell ID.
    #[must_use]
    pub const fn spell_id(self) -> Option<u32> {
        match self.kind {
            AuraUpdateKind::Removed => None,
            AuraUpdateKind::Active(fields) => Some(fields.spell_id),
        }
    }

    /// Returns active fields, or `None` for a removal record.
    #[must_use]
    pub const fn fields(&self) -> Option<&AuraUpdateFields> {
        match &self.kind {
            AuraUpdateKind::Removed => None,
            AuraUpdateKind::Active(fields) => Some(fields),
        }
    }

    pub(crate) fn encoded_len(self) -> Result<usize, SpellStateError> {
        match self.kind {
            AuraUpdateKind::Removed => Ok(5),
            AuraUpdateKind::Active(fields) => {
                let mut length = 8_usize;
                if let Some(caster) = fields.caster {
                    length = checked_add(length, caster.encoded_packed_len(), "aura caster GUID")?;
                }
                if fields.duration.is_some() {
                    length = checked_add(length, 8, "aura duration")?;
                }
                Ok(length)
            }
        }
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let visual_slot = reader.read_u8()?;
        let spell_id = reader.read_u32_le()?;
        if spell_id == 0 {
            return Ok(Self::removed(visual_slot));
        }

        let flags = AuraUpdateFlags::from_bits(reader.read_u8()?);
        let level = reader.read_u8()?;
        let stack_count = reader.read_u8()?;
        let caster = if flags.includes_caster() {
            Some(Guid::read_packed(reader)?)
        } else {
            None
        };
        let duration = if flags.includes_duration() {
            Some(AuraDuration::new(
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ))
        } else {
            None
        };
        let fields =
            AuraUpdateFields::try_new(spell_id, flags, level, stack_count, caster, duration)?;
        Ok(Self::active(visual_slot, fields))
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), SpellStateError> {
        writer.write_u8(self.visual_slot)?;
        match self.kind {
            AuraUpdateKind::Removed => writer.write_u32_le(0)?,
            AuraUpdateKind::Active(fields) => {
                writer.write_u32_le(fields.spell_id)?;
                writer.write_u8(fields.flags.bits())?;
                writer.write_u8(fields.level)?;
                writer.write_u8(fields.stack_count)?;
                if let Some(caster) = fields.caster {
                    caster.write_packed(writer)?;
                }
                if let Some(duration) = fields.duration {
                    writer.write_u32_le(duration.duration)?;
                    writer.write_u32_le(duration.time_left)?;
                }
            }
        }
        Ok(())
    }
}

/// Full aura snapshot (`SMSG_AURA_UPDATE_ALL`, S→C, opcode `0x0495`).
///
/// Body contains a packed unit GUID, then zero or more aura records through
/// body end. No record count exists. Each record makes progress by at least
/// five bytes; the available body bounds record work and allocation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuraUpdateAll {
    unit: Guid,
    updates: Vec<AuraUpdate>,
}

impl SmsgAuraUpdateAll {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0495;

    /// Constructs a snapshot from validated records.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(unit: Guid, updates: Vec<AuraUpdate>) -> Result<Self, SpellStateError> {
        Ok(Self { unit, updates })
    }

    /// Returns the unit GUID.
    pub const fn unit(&self) -> Guid {
        self.unit
    }

    /// Borrows records in wire order.
    #[must_use]
    pub fn updates(&self) -> &[AuraUpdate] {
        &self.updates
    }

    /// Decodes a complete packed-GUID-prefixed record stream.
    ///
    /// Records continue until body end; a partial record is truncation, while
    /// a complete additional record is part of this variable-length message.
    ///
    /// # Errors
    /// Returns typed truncation, packed-GUID, allocation, or size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let unit = Guid::read_packed(reader)?;
        let mut updates = Vec::new();
        while reader.remaining()? != 0 {
            let remaining = reader.remaining()?;
            if remaining < 5 {
                return Err(ReadError::Truncated {
                    offset: reader.position(),
                    needed: 5,
                    remaining,
                }
                .into());
            }
            let update = AuraUpdate::read(reader)?;
            updates
                .try_reserve(1)
                .map_err(|source| allocation_error("aura updates", source))?;
            updates.push(update);
        }
        Self::try_new(unit, updates)
    }

    /// Returns exact encoded body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns checked-size errors if packed records overflow host length.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        let mut length = self.unit.encoded_packed_len();
        for update in &self.updates {
            length = checked_add(length, update.encoded_len()?, "aura update list")?;
        }
        Ok(length)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, packed-GUID, or output-allocation errors; no
    /// partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        for update in &self.updates {
            update.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn allocation_error(field: &'static str, source: TryReserveError) -> SpellStateError {
    SpellStateError::Allocation { field, source }
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, SpellStateError> {
    total
        .checked_add(amount)
        .ok_or(SpellStateError::LengthOverflow { field })
}
