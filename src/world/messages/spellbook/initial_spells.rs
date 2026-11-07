//! Wire message `SMSG_INITIAL_SPELLS` (S→C, opcode `0x012A`).

use std::collections::TryReserveError;

use super::SpellbookError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// One six-byte initial-spell record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InitialSpell {
    /// Raw spell identifier.
    pub spell_id: u32,
    /// Uninterpreted u16 retained by the native record.
    pub unknown: u16,
}

/// One sixteen-byte initial cooldown record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CooldownSpell {
    /// Raw spell identifier.
    pub spell_id: u32,
    /// Raw cast-item identifier.
    pub item_id: u16,
    /// Raw spell-category value.
    pub spell_category: u16,
    /// Raw cooldown milliseconds.
    pub cooldown: u32,
    /// Raw category-cooldown milliseconds, including high flag bits.
    pub category_cooldown: u32,
}

/// Candidate fields for `SMSG_INITIAL_SPELLS`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InitialSpellsFields {
    /// Raw leading u8.
    pub unknown: u8,
    /// Counted six-byte initial-spell records.
    pub initial_spells: Vec<InitialSpell>,
    /// Counted sixteen-byte cooldown records.
    pub cooldowns: Vec<CooldownSpell>,
}

/// Spellbook initialization body (`SMSG_INITIAL_SPELLS`, S→C, opcode
/// `0x012A`).
///
/// Layout: raw u8, u16 initial-spell count and six-byte records, then u16
/// cooldown count and sixteen-byte records. Both counts derive from owned
/// records; all record words, including category-cooldown flags, stay raw.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInitialSpells(InitialSpellsFields);

impl TryFrom<InitialSpellsFields> for SmsgInitialSpells {
    type Error = SpellbookError;

    fn try_from(fields: InitialSpellsFields) -> Result<Self, Self::Error> {
        count_u16(fields.initial_spells.len(), "initial spells")?;
        count_u16(fields.cooldowns.len(), "cooldowns")?;
        Ok(Self(fields))
    }
}

impl SmsgInitialSpells {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x012A;

    /// Constructs a message after validating both u16 record counts.
    ///
    /// # Errors
    /// Returns `CountOverflow` if either collection exceeds `u16::MAX` records.
    pub fn try_new(fields: InitialSpellsFields) -> Result<Self, SpellbookError> {
        Self::try_from(fields)
    }

    /// Borrows validated message fields.
    #[must_use]
    pub const fn fields(&self) -> &InitialSpellsFields {
        &self.0
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// Each count's full fixed-width region is checked against the remaining
    /// body before reserving a vector or iterating. No application cap narrows
    /// the native u16 count range.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, count, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        let unknown = reader.read_u8()?;

        let spell_count = reader.read_u16_le()?;
        let spell_region_length =
            checked_mul(usize::from(spell_count), 6, "initial-spell records")?;
        let spell_region = reader.take_with_minimum_remaining(spell_region_length, 2)?;
        let mut spell_reader = Reader::new(spell_region);
        let mut initial_spells = Vec::new();
        initial_spells
            .try_reserve_exact(usize::from(spell_count))
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "initial spells",
                source,
            })?;
        for _ in 0..spell_count {
            initial_spells.push(InitialSpell {
                spell_id: spell_reader.read_u32_le()?,
                unknown: spell_reader.read_u16_le()?,
            });
        }
        spell_reader.finish()?;

        let cooldown_count = reader.read_u16_le()?;
        let cooldown_region_length =
            checked_mul(usize::from(cooldown_count), 16, "cooldown records")?;
        let cooldown_region = reader.take(cooldown_region_length)?;
        let mut cooldown_reader = Reader::new(cooldown_region);
        let mut cooldowns = Vec::new();
        cooldowns
            .try_reserve_exact(usize::from(cooldown_count))
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "cooldowns",
                source,
            })?;
        for _ in 0..cooldown_count {
            cooldowns.push(CooldownSpell {
                spell_id: cooldown_reader.read_u32_le()?,
                item_id: cooldown_reader.read_u16_le()?,
                spell_category: cooldown_reader.read_u16_le()?,
                cooldown: cooldown_reader.read_u32_le()?,
                category_cooldown: cooldown_reader.read_u32_le()?,
            });
        }
        cooldown_reader.finish()?;
        Self::try_new(InitialSpellsFields {
            unknown,
            initial_spells,
            cooldowns,
        })
    }

    /// Returns exact body length with checked count and size arithmetic.
    ///
    /// # Errors
    /// Returns count or checked-size errors if the wire representation cannot
    /// be formed on this host.
    pub fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        count_u16(self.0.initial_spells.len(), "initial spells")?;
        count_u16(self.0.cooldowns.len(), "cooldowns")?;
        let mut length = 5_usize;
        length = checked_add(
            length,
            checked_mul(self.0.initial_spells.len(), 6, "initial-spell records")?,
            "initial-spell body",
        )?;
        checked_add(
            length,
            checked_mul(self.0.cooldowns.len(), 16, "cooldown records")?,
            "cooldown body",
        )
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns count, checked-size, or output-allocation errors; no partial
    /// buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.0.unknown)?;
        writer.write_u16_le(count_u16(self.0.initial_spells.len(), "initial spells")?)?;
        for spell in &self.0.initial_spells {
            writer.write_u32_le(spell.spell_id)?;
            writer.write_u16_le(spell.unknown)?;
        }
        writer.write_u16_le(count_u16(self.0.cooldowns.len(), "cooldowns")?)?;
        for cooldown in &self.0.cooldowns {
            writer.write_u32_le(cooldown.spell_id)?;
            writer.write_u16_le(cooldown.item_id)?;
            writer.write_u16_le(cooldown.spell_category)?;
            writer.write_u32_le(cooldown.cooldown)?;
            writer.write_u32_le(cooldown.category_cooldown)?;
        }
        Ok(writer.finish())
    }
}

fn count_u16(count: usize, field: &'static str) -> Result<u16, SpellbookError> {
    u16::try_from(count).map_err(|_| SpellbookError::CountOverflow {
        field,
        count,
        maximum: usize::from(u16::MAX),
    })
}

fn checked_mul(count: usize, width: usize, field: &'static str) -> Result<usize, SpellbookError> {
    count
        .checked_mul(width)
        .ok_or(SpellbookError::LengthOverflow { field })
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, SpellbookError> {
    total
        .checked_add(amount)
        .ok_or(SpellbookError::LengthOverflow { field })
}
