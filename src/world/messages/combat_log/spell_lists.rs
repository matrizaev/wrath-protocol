//! Counted dispel and spell-steal log records (`0x027B`, `0x0333`).

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One dispelled spell and its raw dispel-method octet.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct DispelledSpellRecord {
    spell_id: u32,
    method: u8,
}

impl DispelledSpellRecord {
    /// Creates one dispelled-spell record without restricting method values.
    pub const fn new(spell_id: u32, method: u8) -> Self {
        Self { spell_id, method }
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns raw dispel-method octet.
    #[must_use]
    pub const fn method(self) -> u8 {
        self.method
    }
}

/// `SMSG_SPELLDISPELLOG` (`0x027B`, S→C).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellDispelLog {
    victim: Guid,
    caster: Guid,
    dispel_spell_id: u32,
    unknown: u8,
    spells: Vec<DispelledSpellRecord>,
}

impl SmsgSpellDispelLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x027B;

    /// Constructs one counted dispel log after validating wire count width.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if record count exceeds u32 width.
    pub fn try_new(
        victim: Guid,
        caster: Guid,
        dispel_spell_id: u32,
        unknown: u8,
        spells: Vec<DispelledSpellRecord>,
    ) -> Result<Self, CombatLogError> {
        wire_count(spells.len(), "dispel spell count")?;
        Ok(Self {
            victim,
            caster,
            dispel_spell_id,
            unknown,
            spells,
        })
    }

    /// Returns victim GUID.
    pub const fn victim(&self) -> Guid {
        self.victim
    }

    /// Returns caster GUID.
    pub const fn caster(&self) -> Guid {
        self.caster
    }

    /// Returns raw triggering dispel-spell identifier.
    #[must_use]
    pub const fn dispel_spell_id(&self) -> u32 {
        self.dispel_spell_id
    }

    /// Returns raw unknown octet.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }

    /// Borrows ordered dispelled-spell records.
    #[must_use]
    pub fn spells(&self) -> &[DispelledSpellRecord] {
        &self.spells
    }

    /// Decodes one complete body, checking count feasibility before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, count-width, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let victim = Guid::read_packed(reader)?;
        let caster = Guid::read_packed(reader)?;
        let dispel_spell_id = reader.read_u32_le()?;
        let unknown = reader.read_u8()?;
        let spells = read_despelled_spells(reader)?;
        Self::try_new(victim, caster, dispel_spell_id, unknown, spells)
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if count or body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        wire_count(self.spells.len(), "dispel spell count")?;
        let header = checked_add(
            checked_add(
                self.victim.encoded_packed_len(),
                self.caster.encoded_packed_len(),
                "dispel-log packed GUIDs",
            )?,
            9,
            "dispel-log fixed fields",
        )?;
        checked_add(header, record_len(self.spells.len())?, "dispel-log body")
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let count = wire_count(self.spells.len(), "dispel spell count")?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.victim.write_packed(&mut writer)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.dispel_spell_id)?;
        writer.write_u8(self.unknown)?;
        writer.write_u32_le(count)?;
        for spell in &self.spells {
            writer.write_u32_le(spell.spell_id)?;
            writer.write_u8(spell.method)?;
        }
        Ok(writer.finish())
    }
}

/// One stolen spell and its raw action octet.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellStealRecord {
    spell_id: u32,
    action: u8,
}

impl SpellStealRecord {
    /// Creates one spell-steal record without restricting action values.
    pub const fn new(spell_id: u32, action: u8) -> Self {
        Self { spell_id, action }
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns raw action octet.
    #[must_use]
    pub const fn action(self) -> u8 {
        self.action
    }
}

/// `SMSG_SPELLSTEALLOG` (`0x0333`, S→C).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellStealLog {
    victim: Guid,
    caster: Guid,
    spell_id: u32,
    unknown: u8,
    steals: Vec<SpellStealRecord>,
}

impl SmsgSpellStealLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0333;

    /// Constructs one counted spell-steal log after validating count width.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if record count exceeds u32 width.
    pub fn try_new(
        victim: Guid,
        caster: Guid,
        spell_id: u32,
        unknown: u8,
        steals: Vec<SpellStealRecord>,
    ) -> Result<Self, CombatLogError> {
        wire_count(steals.len(), "spell-steal count")?;
        Ok(Self {
            victim,
            caster,
            spell_id,
            unknown,
            steals,
        })
    }

    /// Returns victim GUID.
    pub const fn victim(&self) -> Guid {
        self.victim
    }

    /// Returns caster GUID.
    pub const fn caster(&self) -> Guid {
        self.caster
    }

    /// Returns raw triggering spell identifier.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Returns raw unknown octet.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }

    /// Borrows ordered spell-steal records.
    #[must_use]
    pub fn steals(&self) -> &[SpellStealRecord] {
        &self.steals
    }

    /// Decodes one complete body, checking count feasibility before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, count-width, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let victim = Guid::read_packed(reader)?;
        let caster = Guid::read_packed(reader)?;
        let spell_id = reader.read_u32_le()?;
        let unknown = reader.read_u8()?;
        let steals = read_spell_steals(reader)?;
        Self::try_new(victim, caster, spell_id, unknown, steals)
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if count or body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        wire_count(self.steals.len(), "spell-steal count")?;
        let header = checked_add(
            checked_add(
                self.victim.encoded_packed_len(),
                self.caster.encoded_packed_len(),
                "spell-steal packed GUIDs",
            )?,
            9,
            "spell-steal fixed fields",
        )?;
        checked_add(header, record_len(self.steals.len())?, "spell-steal body")
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let count = wire_count(self.steals.len(), "spell-steal count")?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.victim.write_packed(&mut writer)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_u8(self.unknown)?;
        writer.write_u32_le(count)?;
        for steal in &self.steals {
            writer.write_u32_le(steal.spell_id)?;
            writer.write_u8(steal.action)?;
        }
        Ok(writer.finish())
    }
}

fn read_despelled_spells(
    reader: &mut Reader<'_>,
) -> Result<Vec<DispelledSpellRecord>, CombatLogError> {
    let count = read_record_count(reader, "dispel spell count")?;
    let mut spells = Vec::new();
    spells
        .try_reserve_exact(count)
        .map_err(|source| crate::codec::ReadError::Allocation { source })?;
    for _ in 0..count {
        spells.push(DispelledSpellRecord::new(
            reader.read_u32_le()?,
            reader.read_u8()?,
        ));
    }
    Ok(spells)
}

fn read_spell_steals(reader: &mut Reader<'_>) -> Result<Vec<SpellStealRecord>, CombatLogError> {
    let count = read_record_count(reader, "spell-steal count")?;
    let mut steals = Vec::new();
    steals
        .try_reserve_exact(count)
        .map_err(|source| crate::codec::ReadError::Allocation { source })?;
    for _ in 0..count {
        steals.push(SpellStealRecord::new(
            reader.read_u32_le()?,
            reader.read_u8()?,
        ));
    }
    Ok(steals)
}

fn read_record_count(
    reader: &mut Reader<'_>,
    field: &'static str,
) -> Result<usize, CombatLogError> {
    let count_word = reader.read_u32_le()?;
    let count =
        usize::try_from(count_word).map_err(|_| CombatLogError::LengthOverflow { field })?;
    let minimum_bytes = count.checked_mul(5).ok_or(CombatLogError::LengthOverflow {
        field: "minimum counted spell record bytes",
    })?;
    reader.require_remaining(minimum_bytes)?;
    Ok(count)
}

fn record_len(count: usize) -> Result<usize, CombatLogError> {
    count.checked_mul(5).ok_or(CombatLogError::LengthOverflow {
        field: "counted spell record bytes",
    })
}

fn wire_count(count: usize, field: &'static str) -> Result<u32, CombatLogError> {
    u32::try_from(count).map_err(|_| CombatLogError::LengthOverflow { field })
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, CombatLogError> {
    total
        .checked_add(amount)
        .ok_or(CombatLogError::LengthOverflow { field })
}
