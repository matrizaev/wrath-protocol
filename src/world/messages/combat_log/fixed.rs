//! Fixed-layout combat-log notifications with build-12340 native layouts.

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Construction fields for `SMSG_SPELLHEALLOG`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellHealLogFields {
    /// Victim packed GUID.
    pub victim: Guid,
    /// Caster packed GUID.
    pub caster: Guid,
    /// Raw spell identifier.
    pub spell_id: u32,
    /// Raw damage word.
    pub damage: u32,
    /// Raw overheal word.
    pub overheal: u32,
    /// Raw absorb word.
    pub absorb: u32,
    /// Raw critical-selector octet.
    pub critical: u8,
    /// Raw trailing octet.
    pub unknown: u8,
}

/// `SMSG_SPELLHEALLOG` (`0x0150`): packed GUIDs and fixed raw log fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellHealLog {
    victim: Guid,
    caster: Guid,
    spell_id: u32,
    damage: u32,
    overheal: u32,
    absorb: u32,
    critical: u8,
    unknown: u8,
}

impl SmsgSpellHealLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0150;

    /// Creates one heal-log notification from raw wire fields.
    pub const fn new(fields: SpellHealLogFields) -> Self {
        Self {
            victim: fields.victim,
            caster: fields.caster,
            spell_id: fields.spell_id,
            damage: fields.damage,
            overheal: fields.overheal,
            absorb: fields.absorb,
            critical: fields.critical,
            unknown: fields.unknown,
        }
    }

    /// Returns victim GUID.
    pub const fn victim(self) -> Guid {
        self.victim
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns raw damage word.
    #[must_use]
    pub const fn damage(self) -> u32 {
        self.damage
    }

    /// Returns raw overheal word.
    #[must_use]
    pub const fn overheal(self) -> u32 {
        self.overheal
    }

    /// Returns raw absorb word.
    #[must_use]
    pub const fn absorb(self) -> u32 {
        self.absorb
    }

    /// Returns raw critical-selector octet.
    #[must_use]
    pub const fn critical(self) -> u8 {
        self.critical
    }

    /// Returns raw trailing octet.
    #[must_use]
    pub const fn unknown(self) -> u8 {
        self.unknown
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for truncation or trailing bytes.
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
        let damage = reader.read_u32_le()?;
        let overheal = reader.read_u32_le()?;
        let absorb = reader.read_u32_le()?;
        let critical = reader.read_u8()?;
        let unknown = reader.read_u8()?;
        Ok(Self::new(SpellHealLogFields {
            victim,
            caster,
            spell_id,
            damage,
            overheal,
            absorb,
            critical,
            unknown,
        }))
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if packed GUID lengths cannot be added.
    pub fn encoded_body_len(self) -> Result<usize, CombatLogError> {
        packed_pair_len(self.victim, self.caster, 18, "spell-heal body")
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error if output allocation or byte writing fails.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.victim.write_packed(&mut writer)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_u32_le(self.damage)?;
        writer.write_u32_le(self.overheal)?;
        writer.write_u32_le(self.absorb)?;
        writer.write_u8(self.critical)?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}

/// `SMSG_SPELLENERGIZELOG` (`0x0151`): packed GUIDs and raw u32 fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellEnergizeLog {
    victim: Guid,
    caster: Guid,
    spell_id: u32,
    power_type: u32,
    amount: u32,
}

impl SmsgSpellEnergizeLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0151;

    /// Creates one energize-log notification.
    pub const fn new(
        victim: Guid,
        caster: Guid,
        spell_id: u32,
        power_type: u32,
        amount: u32,
    ) -> Self {
        Self {
            victim,
            caster,
            spell_id,
            power_type,
            amount,
        }
    }

    /// Returns victim GUID.
    pub const fn victim(self) -> Guid {
        self.victim
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns raw power-type word.
    #[must_use]
    pub const fn power_type(self) -> u32 {
        self.power_type
    }

    /// Returns raw amount word.
    #[must_use]
    pub const fn amount(self) -> u32 {
        self.amount
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for truncation or trailing bytes.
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
        let power_type = reader.read_u32_le()?;
        let amount = reader.read_u32_le()?;
        Ok(Self::new(victim, caster, spell_id, power_type, amount))
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if packed GUID lengths cannot be added.
    pub fn encoded_body_len(self) -> Result<usize, CombatLogError> {
        packed_pair_len(self.victim, self.caster, 12, "spell-energize body")
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error if output allocation or byte writing fails.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.victim.write_packed(&mut writer)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_u32_le(self.power_type)?;
        writer.write_u32_le(self.amount)?;
        Ok(writer.finish())
    }
}

/// `SMSG_ENCHANTMENTLOG` (`0x01D7`): packed GUIDs followed by item and spell IDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEnchantmentLog {
    target: Guid,
    caster: Guid,
    item_id: u32,
    spell_id: u32,
}

impl SmsgEnchantmentLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01D7;

    /// Creates one enchantment-log notification using the native body layout.
    pub const fn new(target: Guid, caster: Guid, item_id: u32, spell_id: u32) -> Self {
        Self {
            target,
            caster,
            item_id,
            spell_id,
        }
    }

    /// Returns target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns raw item identifier.
    #[must_use]
    pub const fn item_id(self) -> u32 {
        self.item_id
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let target = Guid::read_packed(reader)?;
        let caster = Guid::read_packed(reader)?;
        let item_id = reader.read_u32_le()?;
        let spell_id = reader.read_u32_le()?;
        Ok(Self::new(target, caster, item_id, spell_id))
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if packed GUID lengths cannot be added.
    pub fn encoded_body_len(self) -> Result<usize, CombatLogError> {
        let guid_bytes = self
            .target
            .encoded_packed_len()
            .checked_add(self.caster.encoded_packed_len())
            .ok_or(CombatLogError::LengthOverflow {
                field: "enchantment-log packed GUIDs",
            })?;
        guid_bytes
            .checked_add(8)
            .ok_or(CombatLogError::LengthOverflow {
                field: "enchantment-log scalar fields",
            })
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error if output allocation or byte writing fails.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.target.write_packed(&mut writer)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.spell_id)?;
        Ok(writer.finish())
    }
}

/// `SMSG_PARTYKILLLOG` (`0x01F5`): two full little-endian GUIDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPartyKillLog {
    player_with_killing_blow: Guid,
    victim: Guid,
}

impl SmsgPartyKillLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01F5;

    /// Creates party-kill notification.
    pub const fn new(player_with_killing_blow: Guid, victim: Guid) -> Self {
        Self {
            player_with_killing_blow,
            victim,
        }
    }

    /// Returns killer GUID.
    pub const fn player_with_killing_blow(self) -> Guid {
        self.player_with_killing_blow
    }

    /// Returns victim GUID.
    pub const fn victim(self) -> Guid {
        self.victim
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let player_with_killing_blow = Guid::read_full(reader)?;
        let victim = Guid::read_full(reader)?;
        Ok(Self::new(player_with_killing_blow, victim))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        16
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        write_full_guid(self.player_with_killing_blow, &mut writer)?;
        write_full_guid(self.victim, &mut writer)?;
        Ok(writer.finish())
    }
}

/// `SMSG_SPELLDAMAGESHIELD` (`0x024F`) with full GUIDs and raw u32 fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellDamageShield {
    victim: Guid,
    caster: Guid,
    spell_id: u32,
    damage: u32,
    overkill: u32,
    school: u32,
}

impl SmsgSpellDamageShield {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x024F;

    /// Creates one spell damage-shield notification.
    pub const fn new(
        victim: Guid,
        caster: Guid,
        spell_id: u32,
        damage: u32,
        overkill: u32,
        school: u32,
    ) -> Self {
        Self {
            victim,
            caster,
            spell_id,
            damage,
            overkill,
            school,
        }
    }

    /// Returns victim GUID.
    pub const fn victim(self) -> Guid {
        self.victim
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns raw damage amount.
    #[must_use]
    pub const fn damage(self) -> u32 {
        self.damage
    }

    /// Returns raw overkill amount.
    #[must_use]
    pub const fn overkill(self) -> u32 {
        self.overkill
    }

    /// Returns raw school word.
    #[must_use]
    pub const fn school(self) -> u32 {
        self.school
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let victim = Guid::read_full(reader)?;
        let caster = Guid::read_full(reader)?;
        let spell_id = reader.read_u32_le()?;
        let damage = reader.read_u32_le()?;
        let overkill = reader.read_u32_le()?;
        let school = reader.read_u32_le()?;
        Ok(Self::new(
            victim, caster, spell_id, damage, overkill, school,
        ))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        32
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        write_full_guid(self.victim, &mut writer)?;
        write_full_guid(self.caster, &mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_u32_le(self.damage)?;
        writer.write_u32_le(self.overkill)?;
        writer.write_u32_le(self.school)?;
        Ok(writer.finish())
    }
}

/// `SMSG_SPELLINSTAKILLLOG` (`0x032F`): caster, target, spell ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellInstakillLog {
    caster: Guid,
    target: Guid,
    spell_id: u32,
}

impl SmsgSpellInstakillLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x032F;

    /// Creates one instant-kill log notification.
    pub const fn new(caster: Guid, target: Guid, spell_id: u32) -> Self {
        Self {
            caster,
            target,
            spell_id,
        }
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let caster = Guid::read_full(reader)?;
        let target = Guid::read_full(reader)?;
        let spell_id = reader.read_u32_le()?;
        Ok(Self::new(caster, target, spell_id))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        20
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        write_full_guid(self.caster, &mut writer)?;
        write_full_guid(self.target, &mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        Ok(writer.finish())
    }
}

/// `SMSG_SPELLORDAMAGE_IMMUNE` (`0x0263`): full GUIDs, spell, and u8 selector.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellOrDamageImmune {
    caster: Guid,
    target: Guid,
    spell_id: u32,
    debug_log_format: u8,
}

impl SmsgSpellOrDamageImmune {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0263;

    /// Creates one spell-or-damage-immune notification.
    pub const fn new(caster: Guid, target: Guid, spell_id: u32, debug_log_format: u8) -> Self {
        Self {
            caster,
            target,
            spell_id,
            debug_log_format,
        }
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns raw debug-selector octet.
    #[must_use]
    pub const fn debug_log_format(self) -> u8 {
        self.debug_log_format
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let caster = Guid::read_full(reader)?;
        let target = Guid::read_full(reader)?;
        let spell_id = reader.read_u32_le()?;
        let debug_log_format = reader.read_u8()?;
        Ok(Self::new(caster, target, spell_id, debug_log_format))
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        21
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        write_full_guid(self.caster, &mut writer)?;
        write_full_guid(self.target, &mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_u8(self.debug_log_format)?;
        Ok(writer.finish())
    }
}

fn packed_pair_len(
    first: Guid,
    second: Guid,
    fixed_tail: usize,
    field: &'static str,
) -> Result<usize, CombatLogError> {
    let guid_bytes = first
        .encoded_packed_len()
        .checked_add(second.encoded_packed_len())
        .ok_or(CombatLogError::LengthOverflow { field })?;
    guid_bytes
        .checked_add(fixed_tail)
        .ok_or(CombatLogError::LengthOverflow { field })
}

fn write_full_guid(guid: Guid, writer: &mut Writer) -> Result<(), CombatLogError> {
    writer.write_u64_le(guid.value())?;
    Ok(())
}
