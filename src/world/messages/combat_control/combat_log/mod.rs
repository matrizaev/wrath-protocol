use super::{CombatControlError, decode_empty, encode_empty};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server environmental-damage log (`SMSG_ENVIRONMENTAL_DAMAGE_LOG`, S→C,
/// opcode `0x01FC`).
///
/// Native layout: packed victim GUID, raw damage-type byte, amount, resisted,
/// absorbed (`u32` each). `AzerothCore` writes a full GUID; native packed-GUID
/// reader governs build-12340 client compatibility.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEnvironmentalDamageLog {
    victim: Guid,
    damage_type: u8,
    amount: u32,
    resisted: u32,
    absorbed: u32,
}

impl SmsgEnvironmentalDamageLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01FC;

    /// Creates the raw event without catalog or gameplay filtering.
    pub const fn new(
        victim: Guid,
        damage_type: u8,
        amount: u32,
        resisted: u32,
        absorbed: u32,
    ) -> Self {
        Self {
            victim,
            damage_type,
            amount,
            resisted,
            absorbed,
        }
    }

    /// Returns victim GUID.
    pub const fn victim(&self) -> Guid {
        self.victim
    }

    /// Returns raw damage-type byte.
    #[must_use]
    pub const fn damage_type(&self) -> u8 {
        self.damage_type
    }

    /// Returns amount word.
    #[must_use]
    pub const fn amount(&self) -> u32 {
        self.amount
    }

    /// Returns resisted word.
    #[must_use]
    pub const fn resisted(&self) -> u32 {
        self.resisted
    }

    /// Returns absorbed word.
    #[must_use]
    pub const fn absorbed(&self) -> u32 {
        self.absorbed
    }

    /// Decodes packed GUID, type byte and three u32 words.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatControlError> {
        let victim = Guid::read_packed(reader)?;
        let damage_type = reader.read_u8()?;
        let amount = reader.read_u32_le()?;
        let resisted = reader.read_u32_le()?;
        let absorbed = reader.read_u32_le()?;
        Ok(Self::new(victim, damage_type, amount, resisted, absorbed))
    }

    /// Returns exact packed body length.
    /// # Errors
    /// Returns [`CombatControlError`] if validation or checked size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        self.victim
            .encoded_packed_len()
            .checked_add(13)
            .ok_or(CombatControlError::LengthOverflow {
                field: "SMSG_ENVIRONMENTAL_DAMAGE_LOG body",
            })
    }

    /// Encodes native-client packed-GUID layout.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.victim.write_packed(&mut writer)?;
        writer.write_u8(self.damage_type)?;
        writer.write_u32_le(self.amount)?;
        writer.write_u32_le(self.resisted)?;
        writer.write_u32_le(self.absorbed)?;
        Ok(writer.finish())
    }
}

/// Server zone-under-attack notification (`SMSG_ZONE_UNDER_ATTACK`, S→C,
/// opcode `0x0254`).
///
/// Body: one raw little-endian area-ID `u32`; client gameplay range checks are
/// not wire-validity rules.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgZoneUnderAttack {
    area_id: u32,
}

impl SmsgZoneUnderAttack {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0254;

    /// Creates a notification preserving any area-ID value.
    pub const fn new(area_id: u32) -> Self {
        Self { area_id }
    }

    /// Returns raw area ID.
    #[must_use]
    pub const fn area_id(&self) -> u32 {
        self.area_id
    }

    /// Decodes one little-endian u32.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let area_id = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self::new(area_id))
    }

    /// Returns exact body length: four bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(4)
    }

    /// Encodes raw area ID.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.area_id)?;
        Ok(writer.finish())
    }
}

/// Server proc-resist notification (`SMSG_PROCRESIST`, S→C, opcode `0x0260`).
///
/// Body: full caster and target GUIDs, spell ID `u32`, and raw format byte.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgProcResist {
    caster: Guid,
    target: Guid,
    spell_id: u32,
    log_format: u8,
}

impl SmsgProcResist {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0260;

    /// Creates a notification without catalog filtering.
    pub const fn new(caster: Guid, target: Guid, spell_id: u32, log_format: u8) -> Self {
        Self {
            caster,
            target,
            spell_id,
            log_format,
        }
    }

    /// Returns caster GUID.
    pub const fn caster(&self) -> Guid {
        self.caster
    }

    /// Returns target GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Returns raw spell ID.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Returns raw log-format byte.
    #[must_use]
    pub const fn log_format(&self) -> u8 {
        self.log_format
    }

    /// Decodes two full GUIDs, u32 spell ID, and one byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let caster = Guid::read_full(&mut reader)?;
        let target = Guid::read_full(&mut reader)?;
        let spell_id = reader.read_u32_le()?;
        let log_format = reader.read_u8()?;
        reader.finish()?;
        Ok(Self::new(caster, target, spell_id, log_format))
    }

    /// Returns exact body length: twenty-one bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(21)
    }

    /// Encodes full GUIDs, spell ID and raw format byte.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.caster.value())?;
        writer.write_u64_le(self.target.value())?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_u8(self.log_format)?;
        Ok(writer.finish())
    }
}

/// Server ranged-combat timer reset (`SMSG_RESET_RANGED_COMBAT_TIMER`, S→C,
/// opcode `0x0298`).
///
/// Native build-12340 handler attempts one raw little-endian `u32` read, but
/// does not establish read-failure or trailing-byte behavior. Opcode catalog
/// references alone do not describe this body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgResetRangedCombatTimer {
    value: u32,
}

impl SmsgResetRangedCombatTimer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0298;

    /// Creates the notification preserving its raw value.
    pub const fn new(value: u32) -> Self {
        Self { value }
    }

    /// Returns the raw timer field.
    #[must_use]
    pub const fn value(&self) -> u32 {
        self.value
    }

    /// Decodes exactly one little-endian u32.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let value = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self::new(value))
    }

    /// Returns exact body length: four bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(4)
    }

    /// Encodes the raw field.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.value)?;
        Ok(writer.finish())
    }
}

/// Empty server durability-death notification (`SMSG_DURABILITY_DAMAGE_DEATH`,
/// S→C, opcode `0x02BD`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDurabilityDamageDeath;

impl SmsgDurabilityDamageDeath {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02BD;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}
