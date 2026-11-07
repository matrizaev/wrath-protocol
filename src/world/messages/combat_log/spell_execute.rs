//! Counted, effect-selected `SMSG_SPELLLOGEXECUTE` body (`0x024C`).

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Per-target payload carried by a spell-execute effect record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SpellExecuteValue {
    /// Packed target GUID, used by several effect selectors.
    GuidTarget(Guid),
    /// Power-drain/burn target and raw amount, power type, and multiplier bits.
    PowerDrain {
        /// Affected unit.
        target: Guid,
        /// Raw drained amount.
        amount: u32,
        /// Raw power type.
        power: u32,
        /// IEEE-754 multiplier bits, preserved exactly.
        multiplier: F32Bits,
    },
    /// Target and additional attack count.
    ExtraAttacks {
        /// Affected unit.
        target: Guid,
        /// Raw additional-attack count.
        count: u32,
    },
    /// Created item identifier.
    CreateItem(u32),
    /// Raw per-target u32 for a selector with no established field semantics.
    RawU32(u32),
    /// Feed-pet item-entry u32.
    FeedPetItem(u32),
    /// Interrupted target and spell identifier.
    InterruptCast {
        /// Interrupted unit.
        target: Guid,
        /// Raw interrupted spell identifier.
        spell_id: u32,
    },
    /// Durability-damage target, item identifier, and raw final word.
    DurabilityDamage {
        /// Affected unit.
        target: Guid,
        /// Raw item identifier.
        item_id: u32,
        /// Raw final wire word.
        unknown: u32,
    },
}

/// One effect code, its u32 target count, and effect-specific payloads.
///
/// Known 3.3.5 payload-bearing effect codes are validated against value shape.
/// Other effect codes retain raw value and count, with no per-target bytes as
/// selected by the native client dispatch default.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellExecuteLog {
    effect: u32,
    target_count: i32,
    values: Vec<SpellExecuteValue>,
}

impl SpellExecuteLog {
    /// Effect 8: power drain.
    pub const POWER_DRAIN: u32 = 8;
    /// Effect 62: power burn, using native power-drain payload layout.
    pub const POWER_BURN: u32 = 62;
    /// Effect 18: resurrect.
    pub const RESURRECT: u32 = 18;
    /// Effect 19: add extra attacks.
    pub const ADD_EXTRA_ATTACKS: u32 = 19;
    /// Effect 24: create item.
    pub const CREATE_ITEM: u32 = 24;
    /// Effect 28: summon.
    pub const SUMMON: u32 = 28;
    /// Effect 33: open lock.
    pub const OPEN_LOCK: u32 = 33;
    /// Effect 50: transform door.
    pub const TRANS_DOOR: u32 = 50;
    /// Effect 56: summon pet.
    pub const SUMMON_PET: u32 = 56;
    /// Effect 59: open-lock item.
    pub const OPEN_LOCK_ITEM: u32 = 59;
    /// Effect 68: interrupt cast.
    pub const INTERRUPT_CAST: u32 = 68;
    /// Effect 76: summon wild object.
    pub const SUMMON_OBJECT_WILD: u32 = 76;
    /// Effect 81: create house.
    pub const CREATE_HOUSE: u32 = 81;
    /// Effect 83: duel.
    pub const DUEL: u32 = 83;
    /// Effect 101: feed pet.
    pub const FEED_PET: u32 = 101;
    /// Effect 102: dismiss pet.
    pub const DISMISS_PET: u32 = 102;
    /// Effect 104: summon object slot 1.
    pub const SUMMON_OBJECT_SLOT1: u32 = 104;
    /// Effect 105: summon object slot 2.
    pub const SUMMON_OBJECT_SLOT2: u32 = 105;
    /// Effect 106: summon object slot 3.
    pub const SUMMON_OBJECT_SLOT3: u32 = 106;
    /// Effect 107: summon object slot 4.
    pub const SUMMON_OBJECT_SLOT4: u32 = 107;
    /// Effect 111: durability damage.
    pub const DURABILITY_DAMAGE: u32 = 111;
    /// Effect 113: new resurrect.
    pub const RESURRECT_NEW: u32 = 113;
    /// Effect 157: create item 2, with the same u32 item payload as effect 24.
    pub const CREATE_ITEM2: u32 = 157;

    /// Constructs a record with one payload per target.
    ///
    /// # Errors
    /// Returns selector/payload mismatch or count-width errors.
    pub fn try_new(effect: u32, values: Vec<SpellExecuteValue>) -> Result<Self, CombatLogError> {
        let kind = payload_kind(effect).ok_or(CombatLogError::EffectPayloadMismatch {
            effect,
            payload: "a no-payload effect",
        })?;
        if values.iter().any(|value| !value_matches(kind, value)) {
            return Err(CombatLogError::EffectPayloadMismatch {
                effect,
                payload: kind.name(),
            });
        }
        let target_count =
            i32::try_from(values.len()).map_err(|_| CombatLogError::LengthOverflow {
                field: "spell-execute signed target count",
            })?;
        Ok(Self {
            effect,
            target_count,
            values,
        })
    }

    /// Constructs a no-payload effect record, retaining raw target count.
    ///
    /// # Errors
    /// Returns selector/payload mismatch when selector has a defined payload.
    pub fn no_payload(effect: u32, target_count: i32) -> Result<Self, CombatLogError> {
        if payload_kind(effect).is_some() {
            return Err(CombatLogError::EffectPayloadMismatch {
                effect,
                payload: "a defined effect payload",
            });
        }
        Ok(Self {
            effect,
            target_count,
            values: Vec::new(),
        })
    }

    /// Returns raw effect selector.
    #[must_use]
    pub const fn effect(&self) -> u32 {
        self.effect
    }

    /// Returns raw signed target-count word. Nonpositive values select no values.
    #[must_use]
    pub const fn target_count(&self) -> i32 {
        self.target_count
    }

    /// Borrows per-target payloads; empty for no-payload effects.
    #[must_use]
    pub fn values(&self) -> &[SpellExecuteValue] {
        &self.values
    }

    fn encoded_len(&self) -> Result<usize, CombatLogError> {
        let Some(kind) = payload_kind(self.effect) else {
            return Ok(8);
        };
        let mut length = 8_usize;
        for value in &self.values {
            if !value_matches(kind, value) {
                return Err(CombatLogError::EffectPayloadMismatch {
                    effect: self.effect,
                    payload: kind.name(),
                });
            }
            let value_len = payload_len(*value)?;
            length = length
                .checked_add(value_len)
                .ok_or(CombatLogError::LengthOverflow {
                    field: "spell-execute effect record",
                })?;
        }
        Ok(length)
    }

    fn write(&self, writer: &mut Writer) -> Result<(), CombatLogError> {
        writer.write_u32_le(self.effect)?;
        writer.write_i32_le(self.target_count)?;
        for value in &self.values {
            write_value(writer, *value)?;
        }
        Ok(())
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let effect = reader.read_u32_le()?;
        let target_count = reader.read_i32_le()?;
        let mut values = Vec::new();
        if let Some(kind) = payload_kind(effect) {
            let count = if target_count > 0 {
                usize::try_from(target_count).map_err(|_| CombatLogError::LengthOverflow {
                    field: "spell-execute target count",
                })?
            } else {
                0
            };
            let minimum =
                count
                    .checked_mul(kind.minimum_len())
                    .ok_or(CombatLogError::LengthOverflow {
                        field: "minimum spell-execute payload bytes",
                    })?;
            reader.require_remaining(minimum)?;
            values
                .try_reserve_exact(count)
                .map_err(|source| crate::codec::ReadError::Allocation { source })?;
            for _ in 0..count {
                values.push(read_value(reader, kind)?);
            }
        }
        Ok(Self {
            effect,
            target_count,
            values,
        })
    }
}

/// `SMSG_SPELLLOGEXECUTE` (`0x024C`, S→C).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellLogExecute {
    caster: Guid,
    spell_id: u32,
    log_count: i32,
    logs: Vec<SpellExecuteLog>,
}

impl SmsgSpellLogExecute {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x024C;

    /// Constructs one counted spell-execute message.
    ///
    /// # Errors
    /// Returns `LengthOverflow` when outer count or encoded body cannot fit.
    pub fn try_new(
        caster: Guid,
        spell_id: u32,
        logs: Vec<SpellExecuteLog>,
    ) -> Result<Self, CombatLogError> {
        let log_count = i32::try_from(logs.len()).map_err(|_| CombatLogError::LengthOverflow {
            field: "spell-execute signed effect count",
        })?;
        let value = Self {
            caster,
            spell_id,
            log_count,
            logs,
        };
        value.encoded_body_len()?;
        Ok(value)
    }

    /// Returns caster GUID.
    pub const fn caster(&self) -> Guid {
        self.caster
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Returns raw signed effect-count word. Nonpositive values select no logs.
    #[must_use]
    pub const fn log_count(&self) -> i32 {
        self.log_count
    }

    /// Borrows ordered effect records.
    #[must_use]
    pub fn logs(&self) -> &[SpellExecuteLog] {
        &self.logs
    }

    /// Decodes one body prefix, checking positive counts before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, selector, or count errors.
    pub fn decode_body_prefix(input: &[u8]) -> Result<(Self, usize), CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        Ok((message, reader.position()))
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let caster = Guid::read_packed(reader)?;
        let spell_id = reader.read_u32_le()?;
        let log_count = reader.read_i32_le()?;
        let count = if log_count > 0 {
            usize::try_from(log_count).map_err(|_| CombatLogError::LengthOverflow {
                field: "spell-execute effect count",
            })?
        } else {
            0
        };
        let minimum = count.checked_mul(8).ok_or(CombatLogError::LengthOverflow {
            field: "minimum spell-execute effect bytes",
        })?;
        reader.require_remaining(minimum)?;
        let mut logs = Vec::new();
        logs.try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            logs.push(SpellExecuteLog::read(reader)?);
        }
        Ok(Self {
            caster,
            spell_id,
            log_count,
            logs,
        })
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, selector, count, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let (message, consumed) = Self::decode_body_prefix(input)?;
        let mut reader = Reader::new(input);
        reader.take(consumed)?;
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length using checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if count or body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        let mut length = self.caster.encoded_packed_len().checked_add(8).ok_or(
            CombatLogError::LengthOverflow {
                field: "spell-execute fixed fields",
            },
        )?;
        for effect_log in &self.logs {
            length = length.checked_add(effect_log.encoded_len()?).ok_or(
                CombatLogError::LengthOverflow {
                    field: "spell-execute body",
                },
            )?;
        }
        Ok(length)
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_i32_le(self.log_count)?;
        for effect_log in &self.logs {
            effect_log.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

#[derive(Clone, Copy)]
enum PayloadKind {
    Guid,
    PowerDrain,
    ExtraAttacks,
    CreateItem,
    RawU32,
    FeedPetItem,
    InterruptCast,
    DurabilityDamage,
}

impl PayloadKind {
    const fn minimum_len(self) -> usize {
        match self {
            Self::Guid => 1,
            Self::PowerDrain => 13,
            Self::ExtraAttacks | Self::InterruptCast => 5,
            Self::CreateItem | Self::RawU32 | Self::FeedPetItem => 4,
            Self::DurabilityDamage => 9,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Guid => "packed-GUID values",
            Self::PowerDrain => "power-drain values",
            Self::ExtraAttacks => "extra-attack values",
            Self::CreateItem => "created-item values",
            Self::RawU32 => "raw u32 values",
            Self::FeedPetItem => "feed-pet item values",
            Self::InterruptCast => "interrupt-cast values",
            Self::DurabilityDamage => "durability-damage values",
        }
    }
}

fn payload_kind(effect: u32) -> Option<PayloadKind> {
    match effect {
        SpellExecuteLog::POWER_DRAIN | SpellExecuteLog::POWER_BURN => Some(PayloadKind::PowerDrain),
        SpellExecuteLog::ADD_EXTRA_ATTACKS => Some(PayloadKind::ExtraAttacks),
        SpellExecuteLog::RESURRECT
        | SpellExecuteLog::SUMMON
        | SpellExecuteLog::OPEN_LOCK
        | SpellExecuteLog::TRANS_DOOR
        | SpellExecuteLog::SUMMON_PET
        | SpellExecuteLog::SUMMON_OBJECT_WILD
        | SpellExecuteLog::CREATE_HOUSE
        | SpellExecuteLog::DUEL
        | SpellExecuteLog::DISMISS_PET
        | SpellExecuteLog::SUMMON_OBJECT_SLOT1
        | SpellExecuteLog::SUMMON_OBJECT_SLOT2
        | SpellExecuteLog::SUMMON_OBJECT_SLOT3
        | SpellExecuteLog::SUMMON_OBJECT_SLOT4
        | SpellExecuteLog::RESURRECT_NEW => Some(PayloadKind::Guid),
        SpellExecuteLog::CREATE_ITEM | SpellExecuteLog::CREATE_ITEM2 => {
            Some(PayloadKind::CreateItem)
        }
        SpellExecuteLog::OPEN_LOCK_ITEM => Some(PayloadKind::RawU32),
        SpellExecuteLog::FEED_PET => Some(PayloadKind::FeedPetItem),
        SpellExecuteLog::INTERRUPT_CAST => Some(PayloadKind::InterruptCast),
        SpellExecuteLog::DURABILITY_DAMAGE => Some(PayloadKind::DurabilityDamage),
        _ => None,
    }
}

fn value_matches(kind: PayloadKind, value: &SpellExecuteValue) -> bool {
    matches!(
        (kind, value),
        (PayloadKind::Guid, SpellExecuteValue::GuidTarget(_))
            | (
                PayloadKind::PowerDrain,
                SpellExecuteValue::PowerDrain { .. }
            )
            | (
                PayloadKind::ExtraAttacks,
                SpellExecuteValue::ExtraAttacks { .. }
            )
            | (PayloadKind::CreateItem, SpellExecuteValue::CreateItem(_))
            | (PayloadKind::RawU32, SpellExecuteValue::RawU32(_))
            | (PayloadKind::FeedPetItem, SpellExecuteValue::FeedPetItem(_))
            | (
                PayloadKind::InterruptCast,
                SpellExecuteValue::InterruptCast { .. }
            )
            | (
                PayloadKind::DurabilityDamage,
                SpellExecuteValue::DurabilityDamage { .. }
            )
    )
}

fn payload_len(value: SpellExecuteValue) -> Result<usize, CombatLogError> {
    match value {
        SpellExecuteValue::GuidTarget(guid) => Ok(guid.encoded_packed_len()),
        SpellExecuteValue::PowerDrain { target, .. } => target
            .encoded_packed_len()
            .checked_add(12)
            .ok_or(CombatLogError::LengthOverflow {
                field: "power-drain value",
            }),
        SpellExecuteValue::ExtraAttacks { target, .. } => target
            .encoded_packed_len()
            .checked_add(4)
            .ok_or(CombatLogError::LengthOverflow {
                field: "extra-attacks value",
            }),
        SpellExecuteValue::CreateItem(_)
        | SpellExecuteValue::RawU32(_)
        | SpellExecuteValue::FeedPetItem(_) => Ok(4),
        SpellExecuteValue::InterruptCast { target, .. } => target
            .encoded_packed_len()
            .checked_add(4)
            .ok_or(CombatLogError::LengthOverflow {
                field: "interrupt-cast value",
            }),
        SpellExecuteValue::DurabilityDamage { target, .. } => target
            .encoded_packed_len()
            .checked_add(8)
            .ok_or(CombatLogError::LengthOverflow {
                field: "durability-damage value",
            }),
    }
}

fn write_value(writer: &mut Writer, value: SpellExecuteValue) -> Result<(), CombatLogError> {
    match value {
        SpellExecuteValue::GuidTarget(target) => target.write_packed(writer)?,
        SpellExecuteValue::PowerDrain {
            target,
            amount,
            power,
            multiplier,
        } => {
            target.write_packed(writer)?;
            writer.write_u32_le(amount)?;
            writer.write_u32_le(power)?;
            writer.write_u32_le(multiplier.bits())?;
        }
        SpellExecuteValue::ExtraAttacks { target, count } => {
            target.write_packed(writer)?;
            writer.write_u32_le(count)?;
        }
        SpellExecuteValue::CreateItem(value)
        | SpellExecuteValue::RawU32(value)
        | SpellExecuteValue::FeedPetItem(value) => writer.write_u32_le(value)?,
        SpellExecuteValue::InterruptCast { target, spell_id } => {
            target.write_packed(writer)?;
            writer.write_u32_le(spell_id)?;
        }
        SpellExecuteValue::DurabilityDamage {
            target,
            item_id,
            unknown,
        } => {
            target.write_packed(writer)?;
            writer.write_u32_le(item_id)?;
            writer.write_u32_le(unknown)?;
        }
    }
    Ok(())
}

fn read_value(
    reader: &mut Reader<'_>,
    kind: PayloadKind,
) -> Result<SpellExecuteValue, CombatLogError> {
    match kind {
        PayloadKind::Guid => Ok(SpellExecuteValue::GuidTarget(Guid::read_packed(reader)?)),
        PayloadKind::PowerDrain => Ok(SpellExecuteValue::PowerDrain {
            target: Guid::read_packed(reader)?,
            amount: reader.read_u32_le()?,
            power: reader.read_u32_le()?,
            multiplier: F32Bits::from_bits(reader.read_u32_le()?),
        }),
        PayloadKind::ExtraAttacks => Ok(SpellExecuteValue::ExtraAttacks {
            target: Guid::read_packed(reader)?,
            count: reader.read_u32_le()?,
        }),
        PayloadKind::CreateItem => Ok(SpellExecuteValue::CreateItem(reader.read_u32_le()?)),
        PayloadKind::RawU32 => Ok(SpellExecuteValue::RawU32(reader.read_u32_le()?)),
        PayloadKind::FeedPetItem => Ok(SpellExecuteValue::FeedPetItem(reader.read_u32_le()?)),
        PayloadKind::InterruptCast => Ok(SpellExecuteValue::InterruptCast {
            target: Guid::read_packed(reader)?,
            spell_id: reader.read_u32_le()?,
        }),
        PayloadKind::DurabilityDamage => Ok(SpellExecuteValue::DurabilityDamage {
            target: Guid::read_packed(reader)?,
            item_id: reader.read_u32_le()?,
            unknown: reader.read_u32_le()?,
        }),
    }
}
