//! Wire message `SMSG_SPELL_START` (S→C, opcode `0x0131`).

use super::targets::SpellCastTargets;
use super::{RuneCooldowns, SpellAmmo, SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Validated field set for `SMSG_SPELL_START`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellStartFields {
    /// Packed cast-item GUID; zero or repeated caster GUID remains valid wire data.
    pub cast_item: Guid,
    /// Packed caster GUID.
    pub caster: Guid,
    /// Raw cast counter.
    pub cast_count: u8,
    /// Spell identifier.
    pub spell_id: SpellId,
    /// All raw server cast-flag bits.
    pub flags: u32,
    /// Raw timer word in milliseconds by source naming; no range validation.
    pub timer: u32,
    /// Shared target record.
    pub targets: SpellCastTargets,
    /// Raw power word selected by flag `0x800`.
    pub power: Option<u32>,
    /// Rune transition data selected by flag `0x200000`.
    pub rune_update: Option<RuneCooldowns>,
    /// Ammo metadata selected by flag `0x20`.
    pub ammo: Option<SpellAmmo>,
    /// Two raw words selected by flag `0x400000`.
    pub unknown_23: Option<[u32; 2]>,
}

/// Server spell-start notification (`SMSG_SPELL_START`, S→C, opcode `0x0131`).
///
/// Body: two packed GUIDs, cast count u8, spell ID u32, flags u32, timer u32,
/// shared targets, then fields selected by flags in order: power `0x800`, rune
/// update `0x200000`, ammo `0x20`, and two raw words `0x400000`. Target STRING
/// contributes exactly 128 raw bytes before these suffixes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellStart(SpellStartFields);

impl TryFrom<SpellStartFields> for SmsgSpellStart {
    type Error = SpellCastError;

    fn try_from(fields: SpellStartFields) -> Result<Self, Self::Error> {
        let checks = [
            ("power", 0x0000_0800, fields.power.is_some()),
            ("rune_update", 0x0020_0000, fields.rune_update.is_some()),
            ("ammo", 0x0000_0020, fields.ammo.is_some()),
            ("unknown_23", 0x0040_0000, fields.unknown_23.is_some()),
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
        Ok(Self(fields))
    }
}

impl SmsgSpellStart {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0131;

    /// Constructs a message after validating all flag-selected fields.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when supplied optionals disagree
    /// with raw cast flags.
    pub fn try_new(fields: SpellStartFields) -> Result<Self, SpellCastError> {
        Self::try_from(fields)
    }

    /// Borrows validated message fields.
    #[must_use]
    pub const fn fields(&self) -> &SpellStartFields {
        &self.0
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation, target, packed-GUID, allocation, or invariant
    /// errors. Failure exposes no partially decoded message.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let cast_item = Guid::read_packed(reader)?;
        let caster = Guid::read_packed(reader)?;
        let cast_count = reader.read_u8()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let flags = reader.read_u32_le()?;
        let timer = reader.read_u32_le()?;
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
        let ammo = if flags & 0x0000_0020 != 0 {
            Some(SpellAmmo::new(reader.read_u32_le()?, reader.read_u32_le()?))
        } else {
            None
        };
        let unknown_23 = if flags & 0x0040_0000 != 0 {
            Some([reader.read_u32_le()?, reader.read_u32_le()?])
        } else {
            None
        };
        Self::try_new(SpellStartFields {
            cast_item,
            caster,
            cast_count,
            spell_id,
            flags,
            timer,
            targets,
            power,
            rune_update,
            ammo,
            unknown_23,
        })
    }

    /// Returns exact encoded body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns checked-size errors if body length arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        let fields = &self.0;
        let base = checked_add(
            checked_add(
                fields.cast_item.encoded_packed_len(),
                fields.caster.encoded_packed_len(),
                "spell-start GUIDs",
            )?,
            13,
            "spell-start fixed fields",
        )?;
        let mut length = checked_add(base, fields.targets.encoded_len()?, "spell-start targets")?;
        if fields.power.is_some() {
            length = checked_add(length, 4, "spell-start power")?;
        }
        if let Some(runes) = &fields.rune_update {
            length = checked_add(length, runes.encoded_len(), "spell-start rune update")?;
        }
        if fields.ammo.is_some() {
            length = checked_add(length, 8, "spell-start ammo")?;
        }
        if fields.unknown_23.is_some() {
            length = checked_add(length, 8, "spell-start unknown-23 words")?;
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
        writer.write_u8(fields.cast_count)?;
        writer.write_u32_le(fields.spell_id.value())?;
        writer.write_u32_le(fields.flags)?;
        writer.write_u32_le(fields.timer)?;
        fields.targets.write(&mut writer)?;
        if let Some(power) = fields.power {
            writer.write_u32_le(power)?;
        }
        if let Some(runes) = &fields.rune_update {
            runes.write(&mut writer)?;
        }
        if let Some(ammo) = fields.ammo {
            writer.write_u32_le(ammo.display_id())?;
            writer.write_u32_le(ammo.inventory_type())?;
        }
        if let Some(words) = fields.unknown_23 {
            for word in words {
                writer.write_u32_le(word)?;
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
