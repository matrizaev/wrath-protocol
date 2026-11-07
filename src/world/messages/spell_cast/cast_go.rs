//! Wire message `SMSG_SPELL_GO` (S→C, opcode `0x0132`).

use std::collections::TryReserveError;

use super::targets::{SpellCastTargets, SpellTargetFlags};
use super::{RuneCooldowns, SpellAmmo, SpellCastError, SpellId};
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// One full-GUID hit or miss record in `SMSG_SPELL_GO`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellMiss {
    target: Guid,
    miss_info: u8,
    reflect_result: Option<u8>,
}

impl SpellMiss {
    /// Native miss reason which adds one reflect-result octet.
    pub const REFLECT: u8 = 0x0B;

    /// Constructs a miss while enforcing reflect-tail presence.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` unless reflect result is present
    /// exactly when `miss_info` is `0x0B`.
    pub fn try_new(
        target: Guid,
        miss_info: u8,
        reflect_result: Option<u8>,
    ) -> Result<Self, SpellCastError> {
        let selected = miss_info == Self::REFLECT;
        if selected != reflect_result.is_some() {
            return Err(SpellCastError::ConditionalFieldMismatch {
                field: "spell miss reflect result",
                selector: u32::from(miss_info),
                expected: selected,
                present: reflect_result.is_some(),
            });
        }
        Ok(Self {
            target,
            miss_info,
            reflect_result,
        })
    }

    /// Returns the full target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Returns the raw miss reason.
    #[must_use]
    pub const fn miss_info(self) -> u8 {
        self.miss_info
    }

    /// Returns the selected raw reflect-result octet.
    #[must_use]
    pub const fn reflect_result(self) -> Option<u8> {
        self.reflect_result
    }

    fn encoded_len(self) -> usize {
        9_usize.saturating_add(usize::from(self.reflect_result.is_some()))
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let target = Guid::read_full(reader)?;
        let miss_info = reader.read_u8()?;
        let reflect_result = if miss_info == Self::REFLECT {
            Some(reader.read_u8()?)
        } else {
            None
        };
        Self::try_new(target, miss_info, reflect_result)
    }

    fn write(self, writer: &mut Writer) -> Result<(), SpellCastError> {
        writer.write_u64_le(self.target.value())?;
        writer.write_u8(self.miss_info)?;
        if let Some(reflect_result) = self.reflect_result {
            writer.write_u8(reflect_result)?;
        }
        Ok(())
    }
}

/// Elevation and trajectory delay selected by `ADJUST_MISSILE`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MissileAdjustment {
    elevation: F32Bits,
    delay: u32,
}

impl MissileAdjustment {
    /// Constructs raw missile trajectory values.
    pub const fn new(elevation: F32Bits, delay: u32) -> Self {
        Self { elevation, delay }
    }

    /// Returns the raw elevation float word.
    pub const fn elevation(self) -> F32Bits {
        self.elevation
    }

    /// Returns the raw trajectory delay word.
    #[must_use]
    pub const fn delay(self) -> u32 {
        self.delay
    }
}

/// Validated field set for `SMSG_SPELL_GO`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellGoFields {
    /// Packed cast-item GUID.
    pub cast_item: Guid,
    /// Packed caster GUID.
    pub caster: Guid,
    /// Raw extra-cast count.
    pub extra_casts: u8,
    /// Spell identifier.
    pub spell_id: SpellId,
    /// All raw server cast-flag bits.
    pub flags: u32,
    /// Raw timestamp word.
    pub timestamp: u32,
    /// Full-GUID hit targets, count encoded as u8.
    pub hits: Vec<Guid>,
    /// Miss records, count encoded as u8.
    pub misses: Vec<SpellMiss>,
    /// Shared targets.
    pub targets: SpellCastTargets,
    /// Raw power word selected by flag `0x800`.
    pub power: Option<u32>,
    /// Rune transitions selected by flag `0x200000`.
    pub rune_update: Option<RuneCooldowns>,
    /// Missile adjustment selected by flag `0x20000`.
    pub missile_adjustment: Option<MissileAdjustment>,
    /// Ammo words selected by flag `0x20`.
    pub ammo: Option<SpellAmmo>,
    /// Two raw words selected by flag `0x80000`.
    pub visual_chain: Option<[u32; 2]>,
    /// Raw byte selected by target-mask destination bit `0x40`.
    pub destination_extra: Option<u8>,
}

/// Server spell-go notification (`SMSG_SPELL_GO`, S→C, opcode `0x0132`).
///
/// Body has packed cast-item/caster GUIDs, raw count/spell/flags/timestamp,
/// u8-counted full-GUID hit and miss records, shared targets, then optional
/// fields in native order. STRING target is fixed 128 bytes. Rune cooldowns are
/// present once for each low-six-bit rune transitioning from set to clear.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellGo(SpellGoFields);

impl TryFrom<SpellGoFields> for SmsgSpellGo {
    type Error = SpellCastError;

    fn try_from(fields: SpellGoFields) -> Result<Self, Self::Error> {
        check_count("spell hit targets", fields.hits.len())?;
        check_count("spell miss targets", fields.misses.len())?;
        let checks = [
            ("power", 0x0000_0800, fields.power.is_some()),
            ("rune_update", 0x0020_0000, fields.rune_update.is_some()),
            (
                "missile_adjustment",
                0x0002_0000,
                fields.missile_adjustment.is_some(),
            ),
            ("ammo", 0x0000_0020, fields.ammo.is_some()),
            ("visual_chain", 0x0008_0000, fields.visual_chain.is_some()),
        ];
        for (field, mask, present) in checks {
            let selected = fields.flags & mask != 0;
            if selected != present {
                return Err(SpellCastError::ConditionalFieldMismatch {
                    field,
                    selector: fields.flags,
                    expected: selected,
                    present,
                });
            }
        }
        let destination_selected = fields
            .targets
            .flags()
            .intersects(SpellTargetFlags::DESTINATION_LOCATION);
        if destination_selected != fields.destination_extra.is_some() {
            return Err(SpellCastError::ConditionalFieldMismatch {
                field: "destination_extra",
                selector: fields.targets.flags().bits(),
                expected: destination_selected,
                present: fields.destination_extra.is_some(),
            });
        }
        Ok(Self(fields))
    }
}

impl SmsgSpellGo {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0132;

    /// Constructs a message after validating count and conditional-field invariants.
    ///
    /// # Errors
    /// Returns a count or conditional-field error when fields disagree with
    /// their native u8 counts or flag selectors.
    pub fn try_new(fields: SpellGoFields) -> Result<Self, SpellCastError> {
        Self::try_from(fields)
    }

    /// Borrows validated message fields.
    #[must_use]
    pub const fn fields(&self) -> &SpellGoFields {
        &self.0
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// Count-derived minimum byte requirements are checked before vector
    /// reservation or iteration. Native client allocation limits are not
    /// copied into this codec; wire counts are bounded by their u8 prefixes.
    ///
    /// # Errors
    /// Returns typed truncation, count feasibility/allocation, target, packed
    /// GUID, or conditional-layout errors. Failure exposes no partial message.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let cast_item = Guid::read_packed(reader)?;
        let caster = Guid::read_packed(reader)?;
        let extra_casts = reader.read_u8()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let flags = reader.read_u32_le()?;
        let timestamp = reader.read_u32_le()?;

        let hit_count = usize::from(reader.read_u8()?);
        ensure_count_fits(reader, hit_count, 8, 5, "spell hit targets")?;
        let mut hits = Vec::new();
        hits.try_reserve_exact(hit_count)
            .map_err(|source| allocation_error("spell hit targets", source))?;
        for _ in 0..hit_count {
            hits.push(Guid::read_full(reader)?);
        }

        let miss_count = usize::from(reader.read_u8()?);
        ensure_count_fits(reader, miss_count, 9, 4, "spell miss targets")?;
        let mut misses = Vec::new();
        misses
            .try_reserve_exact(miss_count)
            .map_err(|source| allocation_error("spell miss targets", source))?;
        for _ in 0..miss_count {
            misses.push(SpellMiss::read(reader)?);
        }

        let targets = SpellCastTargets::read(reader)?;
        let power = if flags & 0x0000_0800 != 0 {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        let rune_update = if flags & 0x0020_0000 != 0 {
            Some(RuneCooldowns::read(reader)?)
        } else {
            None
        };
        let missile_adjustment = if flags & 0x0002_0000 != 0 {
            Some(MissileAdjustment::new(
                F32Bits::from_bits(reader.read_u32_le()?),
                reader.read_u32_le()?,
            ))
        } else {
            None
        };
        let ammo = if flags & 0x0000_0020 != 0 {
            Some(SpellAmmo::new(reader.read_u32_le()?, reader.read_u32_le()?))
        } else {
            None
        };
        let visual_chain = if flags & 0x0008_0000 != 0 {
            Some([reader.read_u32_le()?, reader.read_u32_le()?])
        } else {
            None
        };
        let destination_extra = if targets
            .flags()
            .intersects(SpellTargetFlags::DESTINATION_LOCATION)
        {
            Some(reader.read_u8()?)
        } else {
            None
        };
        Self::try_new(SpellGoFields {
            cast_item,
            caster,
            extra_casts,
            spell_id,
            flags,
            timestamp,
            hits,
            misses,
            targets,
            power,
            rune_update,
            missile_adjustment,
            ammo,
            visual_chain,
            destination_extra,
        })
    }

    /// Returns exact encoded body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns checked-size errors if body length arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        let fields = &self.0;
        let mut length = checked_add(
            checked_add(
                checked_add(
                    fields.cast_item.encoded_packed_len(),
                    fields.caster.encoded_packed_len(),
                    "spell-go GUIDs",
                )?,
                15,
                "spell-go fixed fields",
            )?,
            fields
                .hits
                .len()
                .checked_mul(8)
                .ok_or(SpellCastError::LengthOverflow {
                    field: "spell-go hit array",
                })?,
            "spell-go hits",
        )?;
        for miss in &fields.misses {
            length = checked_add(length, miss.encoded_len(), "spell-go misses")?;
        }
        length = checked_add(length, fields.targets.encoded_len()?, "spell-go targets")?;
        if fields.power.is_some() {
            length = checked_add(length, 4, "spell-go power")?;
        }
        if let Some(runes) = &fields.rune_update {
            length = checked_add(length, runes.encoded_len(), "spell-go rune update")?;
        }
        if fields.missile_adjustment.is_some() {
            length = checked_add(length, 8, "spell-go missile adjustment")?;
        }
        if fields.ammo.is_some() {
            length = checked_add(length, 8, "spell-go ammo")?;
        }
        if fields.visual_chain.is_some() {
            length = checked_add(length, 8, "spell-go visual chain")?;
        }
        if fields.destination_extra.is_some() {
            length = checked_add(length, 1, "spell-go destination extra")?;
        }
        Ok(length)
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, packed-GUID, target, or output-allocation errors;
    /// no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let fields = &self.0;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        fields.cast_item.write_packed(&mut writer)?;
        fields.caster.write_packed(&mut writer)?;
        writer.write_u8(fields.extra_casts)?;
        writer.write_u32_le(fields.spell_id.value())?;
        writer.write_u32_le(fields.flags)?;
        writer.write_u32_le(fields.timestamp)?;
        writer.write_u8(u8::try_from(fields.hits.len()).map_err(|_| {
            SpellCastError::CountTooLarge {
                field: "spell hit targets",
                count: fields.hits.len(),
            }
        })?)?;
        for hit in &fields.hits {
            writer.write_u64_le(hit.value())?;
        }
        writer.write_u8(u8::try_from(fields.misses.len()).map_err(|_| {
            SpellCastError::CountTooLarge {
                field: "spell miss targets",
                count: fields.misses.len(),
            }
        })?)?;
        for miss in &fields.misses {
            miss.write(&mut writer)?;
        }
        fields.targets.write(&mut writer)?;
        if let Some(power) = fields.power {
            writer.write_u32_le(power)?;
        }
        if let Some(runes) = &fields.rune_update {
            runes.write(&mut writer)?;
        }
        if let Some(missile) = fields.missile_adjustment {
            writer.write_u32_le(missile.elevation.bits())?;
            writer.write_u32_le(missile.delay)?;
        }
        if let Some(ammo) = fields.ammo {
            writer.write_u32_le(ammo.display_id())?;
            writer.write_u32_le(ammo.inventory_type())?;
        }
        if let Some(words) = fields.visual_chain {
            for word in words {
                writer.write_u32_le(word)?;
            }
        }
        if let Some(value) = fields.destination_extra {
            writer.write_u8(value)?;
        }
        Ok(writer.finish())
    }
}

fn check_count(field: &'static str, count: usize) -> Result<(), SpellCastError> {
    if u8::try_from(count).is_err() {
        return Err(SpellCastError::CountTooLarge { field, count });
    }
    Ok(())
}

fn ensure_count_fits(
    reader: &Reader<'_>,
    count: usize,
    minimum_element_size: usize,
    minimum_remaining: usize,
    field: &'static str,
) -> Result<(), SpellCastError> {
    let needed = count
        .checked_mul(minimum_element_size)
        .and_then(|element_bytes| element_bytes.checked_add(minimum_remaining))
        .ok_or(SpellCastError::LengthOverflow { field })?;
    let remaining = reader.remaining()?;
    if needed > remaining {
        return Err(ReadError::Truncated {
            offset: reader.position(),
            needed,
            remaining,
        }
        .into());
    }
    Ok(())
}

fn allocation_error(field: &'static str, source: TryReserveError) -> SpellCastError {
    SpellCastError::Allocation { field, source }
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, SpellCastError> {
    total
        .checked_add(amount)
        .ok_or(SpellCastError::LengthOverflow { field })
}
