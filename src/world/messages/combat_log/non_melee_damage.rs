//! Wire message `SMSG_SPELLNONMELEEDAMAGELOG` (S→C, opcode `0x0250`).

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Raw optional debug-roll groups on a non-melee damage notification.
///
/// The parent message validates group presence against `hit_info`. Groups are
/// serialized in native order: critical, hit, then attack-table values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct DamageLogDebug {
    critical: Option<[F32Bits; 2]>,
    hit: Option<[F32Bits; 2]>,
    attack_table: Option<[F32Bits; 6]>,
}

impl DamageLogDebug {
    /// Constructs optional raw float groups; parent message validates selectors.
    pub const fn new(
        critical_rolls: Option<[F32Bits; 2]>,
        hit_rolls: Option<[F32Bits; 2]>,
        attack_table_rolls: Option<[F32Bits; 6]>,
    ) -> Self {
        Self {
            critical: critical_rolls,
            hit: hit_rolls,
            attack_table: attack_table_rolls,
        }
    }

    /// Returns critical-roll and threshold words selected by `HitInfo` bit `0x01`.
    #[must_use]
    pub const fn critical_rolls(self) -> Option<[F32Bits; 2]> {
        self.critical
    }

    /// Returns hit-roll and threshold words selected by `HitInfo` bit `0x04`.
    #[must_use]
    pub const fn hit_rolls(self) -> Option<[F32Bits; 2]> {
        self.hit
    }

    /// Returns six attack-table words selected by `HitInfo` bit `0x20`.
    #[must_use]
    pub const fn attack_table_rolls(self) -> Option<[F32Bits; 6]> {
        self.attack_table
    }

    fn encoded_len(self) -> Result<usize, CombatLogError> {
        let mut length = 0_usize;
        if self.critical.is_some() {
            length = checked_add(length, 8, "critical debug rolls")?;
        }
        if self.hit.is_some() {
            length = checked_add(length, 8, "hit debug rolls")?;
        }
        if self.attack_table.is_some() {
            length = checked_add(length, 24, "attack-table debug rolls")?;
        }
        Ok(length)
    }

    fn read(reader: &mut Reader<'_>, hit_info: u32) -> Result<Self, CombatLogError> {
        let critical_rolls = if hit_info & 0x01 != 0 {
            Some([read_f32_bits(reader)?, read_f32_bits(reader)?])
        } else {
            None
        };
        let hit_rolls = if hit_info & 0x04 != 0 {
            Some([read_f32_bits(reader)?, read_f32_bits(reader)?])
        } else {
            None
        };
        let attack_table_rolls = if hit_info & 0x20 != 0 {
            Some([
                read_f32_bits(reader)?,
                read_f32_bits(reader)?,
                read_f32_bits(reader)?,
                read_f32_bits(reader)?,
                read_f32_bits(reader)?,
                read_f32_bits(reader)?,
            ])
        } else {
            None
        };
        Ok(Self::new(critical_rolls, hit_rolls, attack_table_rolls))
    }

    fn write(self, writer: &mut Writer) -> Result<(), CombatLogError> {
        if let Some(values) = self.critical {
            write_f32_bits(writer, &values)?;
        }
        if let Some(values) = self.hit {
            write_f32_bits(writer, &values)?;
        }
        if let Some(values) = self.attack_table {
            write_f32_bits(writer, &values)?;
        }
        Ok(())
    }
}

/// Candidate fields for `SMSG_SPELLNONMELEEDAMAGELOG`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellNonMeleeDamageLogFields {
    /// Packed target GUID.
    pub target: Guid,
    /// Packed attacker GUID.
    pub attacker: Guid,
    /// Raw spell identifier.
    pub spell_id: u32,
    /// Raw damage word.
    pub damage: u32,
    /// Raw overkill word.
    pub overkill: u32,
    /// Raw school octet; no school-catalog validation.
    pub school: u8,
    /// Raw absorbed-damage word.
    pub absorbed_damage: u32,
    /// Raw resisted-damage word.
    pub resisted: u32,
    /// Raw periodic-log octet; no bool normalization.
    pub periodic_log: u8,
    /// Uninterpreted octet retained by the native body.
    pub unused: u8,
    /// Raw blocked-damage word.
    pub blocked: u32,
    /// Raw `HitInfo` mask, including unknown bits.
    pub hit_info: u32,
    /// Raw extension selector; any nonzero value enables debug groups.
    pub extend_flag: u8,
    /// Optional debug groups selected by extension and `HitInfo` bits.
    pub debug: Option<DamageLogDebug>,
}

/// Non-melee damage notification (`SMSG_SPELLNONMELEEDAMAGELOG`, S→C,
/// opcode `0x0250`).
///
/// Base body has two packed GUIDs and 32 fixed bytes. Nonzero extension octet
/// enables optional f32 groups selected by `HitInfo` bits `0x01`, `0x04`, and
/// `0x20` (two, two, and six words). All scalar and float words remain raw.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellNonMeleeDamageLog(SpellNonMeleeDamageLogFields);

impl TryFrom<SpellNonMeleeDamageLogFields> for SmsgSpellNonMeleeDamageLog {
    type Error = CombatLogError;

    fn try_from(fields: SpellNonMeleeDamageLogFields) -> Result<Self, Self::Error> {
        let extension_selected = fields.extend_flag != 0;
        if extension_selected != fields.debug.is_some() {
            return Err(CombatLogError::ConditionalFieldMismatch {
                field: "damage debug extension",
                selector: u32::from(fields.extend_flag),
                expected: extension_selected,
                present: fields.debug.is_some(),
            });
        }
        if let Some(debug) = fields.debug {
            for (field, mask, present) in [
                ("critical debug rolls", 0x01, debug.critical.is_some()),
                ("hit debug rolls", 0x04, debug.hit.is_some()),
                (
                    "attack-table debug rolls",
                    0x20,
                    debug.attack_table.is_some(),
                ),
            ] {
                let selected = fields.hit_info & mask != 0;
                if selected != present {
                    return Err(CombatLogError::ConditionalFieldMismatch {
                        field,
                        selector: fields.hit_info,
                        expected: selected,
                        present,
                    });
                }
            }
        }
        Ok(Self(fields))
    }
}

impl SmsgSpellNonMeleeDamageLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0250;

    /// Constructs a message after validating extension-selected fields.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when extension or `HitInfo` selector
    /// bits disagree with supplied debug groups.
    pub fn try_new(fields: SpellNonMeleeDamageLogFields) -> Result<Self, CombatLogError> {
        Self::try_from(fields)
    }

    /// Borrows validated message fields.
    #[must_use]
    pub const fn fields(&self) -> &SpellNonMeleeDamageLogFields {
        &self.0
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// Native extension flag zero suppresses all debug groups even when their
    /// `HitInfo` bits are set. When nonzero, each known `HitInfo` selector adds its
    /// fixed float group; unknown bits remain raw and add no inferred fields.
    ///
    /// # Errors
    /// Returns typed truncation, packed-GUID, selector, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let target = Guid::read_packed(reader)?;
        let attacker = Guid::read_packed(reader)?;
        let spell_id = reader.read_u32_le()?;
        let damage = reader.read_u32_le()?;
        let overkill = reader.read_u32_le()?;
        let school = reader.read_u8()?;
        let absorbed_damage = reader.read_u32_le()?;
        let resisted = reader.read_u32_le()?;
        let periodic_log = reader.read_u8()?;
        let unused = reader.read_u8()?;
        let blocked = reader.read_u32_le()?;
        let hit_info = reader.read_u32_le()?;
        let extend_flag = reader.read_u8()?;
        let debug = if extend_flag == 0 {
            None
        } else {
            Some(DamageLogDebug::read(reader, hit_info)?)
        };
        Self::try_new(SpellNonMeleeDamageLogFields {
            target,
            attacker,
            spell_id,
            damage,
            overkill,
            school,
            absorbed_damage,
            resisted,
            periodic_log,
            unused,
            blocked,
            hit_info,
            extend_flag,
            debug,
        })
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns checked-size errors if packed-GUID or debug-tail addition
    /// overflows host length.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        let mut length = checked_add(
            self.0.target.encoded_packed_len(),
            self.0.attacker.encoded_packed_len(),
            "damage-log packed GUIDs",
        )?;
        length = checked_add(length, 32, "damage-log base fields")?;
        if let Some(debug) = self.0.debug {
            length = checked_add(length, debug.encoded_len()?, "damage-log debug tail")?;
        }
        Ok(length)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, packed-GUID, or output-allocation errors; no
    /// partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let fields = self.0;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        fields.target.write_packed(&mut writer)?;
        fields.attacker.write_packed(&mut writer)?;
        writer.write_u32_le(fields.spell_id)?;
        writer.write_u32_le(fields.damage)?;
        writer.write_u32_le(fields.overkill)?;
        writer.write_u8(fields.school)?;
        writer.write_u32_le(fields.absorbed_damage)?;
        writer.write_u32_le(fields.resisted)?;
        writer.write_u8(fields.periodic_log)?;
        writer.write_u8(fields.unused)?;
        writer.write_u32_le(fields.blocked)?;
        writer.write_u32_le(fields.hit_info)?;
        writer.write_u8(fields.extend_flag)?;
        if let Some(debug) = fields.debug {
            debug.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn read_f32_bits(reader: &mut Reader<'_>) -> Result<F32Bits, CombatLogError> {
    Ok(F32Bits::from_bits(reader.read_u32_le()?))
}

fn write_f32_bits(writer: &mut Writer, values: &[F32Bits]) -> Result<(), CombatLogError> {
    for value in values {
        writer.write_u32_le(value.bits())?;
    }
    Ok(())
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, CombatLogError> {
    total
        .checked_add(amount)
        .ok_or(CombatLogError::LengthOverflow { field })
}
