//! Selector-dependent `SMSG_PERIODICAURALOG` body (`0x024E`).

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Payload selected by raw aura type in a periodic-aura log.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum AuraLogPayload {
    /// Damage tick fields, including raw school mask and critical octet.
    Damage {
        /// Raw damage.
        damage: u32,
        /// Raw overkill damage.
        overkill: u32,
        /// Raw spell-school word.
        school: u32,
        /// Raw absorbed amount.
        absorbed: u32,
        /// Raw resisted amount.
        resisted: u32,
        /// Raw critical selector byte.
        critical: u8,
    },
    /// Heal tick fields.
    Heal {
        /// Raw healing amount.
        amount: u32,
        /// Raw overhealing amount.
        overheal: u32,
        /// Raw absorbed amount.
        absorbed: u32,
        /// Raw critical selector byte.
        critical: u8,
    },
    /// Power observation or energize fields.
    Power {
        /// Raw power type or miscellaneous value.
        misc_value: u32,
        /// Raw amount.
        amount: u32,
    },
    /// Periodic mana-leech fields.
    ManaLeech {
        /// Raw power type or miscellaneous value.
        misc_value: u32,
        /// Raw amount.
        amount: u32,
        /// IEEE-754 gain-multiplier bits, preserved exactly.
        multiplier: F32Bits,
    },
}

/// One raw aura selector and its conditional payload.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuraLogEntry {
    aura_type: u32,
    payload: Option<AuraLogPayload>,
}

impl AuraLogEntry {
    /// Aura type 3: periodic damage.
    pub const PERIODIC_DAMAGE: u32 = 3;
    /// Aura type 8: periodic heal.
    pub const PERIODIC_HEAL: u32 = 8;
    /// Aura type 20: observed health.
    pub const OBS_MOD_HEALTH: u32 = 20;
    /// Aura type 21: observed power.
    pub const OBS_MOD_POWER: u32 = 21;
    /// Aura type 24: periodic energize.
    pub const PERIODIC_ENERGIZE: u32 = 24;
    /// Aura type 64: periodic mana leech.
    pub const PERIODIC_MANA_LEECH: u32 = 64;
    /// Aura type 89: periodic damage percent.
    pub const PERIODIC_DAMAGE_PERCENT: u32 = 89;

    /// Constructs an aura log after matching known selector to payload shape.
    ///
    /// # Errors
    /// Returns selector/payload mismatch for known conditional layouts.
    pub fn try_new(
        aura_type: u32,
        payload: Option<AuraLogPayload>,
    ) -> Result<Self, CombatLogError> {
        let kind = payload_kind(aura_type);
        if kind.is_some_and(|expected| !payload_matches(expected, payload))
            || kind.is_none() && payload.is_some()
        {
            return Err(CombatLogError::EffectPayloadMismatch {
                effect: aura_type,
                payload: kind.map_or("no payload", PayloadKind::name),
            });
        }
        Ok(Self { aura_type, payload })
    }

    /// Returns raw aura selector.
    #[must_use]
    pub const fn aura_type(self) -> u32 {
        self.aura_type
    }

    /// Returns selector-dependent payload, if this aura type has one.
    #[must_use]
    pub const fn payload(self) -> Option<AuraLogPayload> {
        self.payload
    }

    fn encoded_len(self) -> Result<usize, CombatLogError> {
        let Some(kind) = payload_kind(self.aura_type) else {
            return Ok(4);
        };
        if !payload_matches(kind, self.payload) {
            return Err(CombatLogError::EffectPayloadMismatch {
                effect: self.aura_type,
                payload: kind.name(),
            });
        }
        4_usize
            .checked_add(kind.payload_len())
            .ok_or(CombatLogError::LengthOverflow {
                field: "periodic-aura record",
            })
    }

    fn write(self, writer: &mut Writer) -> Result<(), CombatLogError> {
        writer.write_u32_le(self.aura_type)?;
        if let Some(payload) = self.payload {
            write_payload(writer, payload)?;
        }
        Ok(())
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let aura_type = reader.read_u32_le()?;
        let Some(kind) = payload_kind(aura_type) else {
            return Ok(Self {
                aura_type,
                payload: None,
            });
        };
        let payload = read_payload(reader, kind)?;
        Self::try_new(aura_type, Some(payload))
    }
}

/// `SMSG_PERIODICAURALOG` (`0x024E`, S→C).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPeriodicAuraLog {
    target: Guid,
    caster: Guid,
    spell_id: u32,
    aura_count: i32,
    auras: Vec<AuraLogEntry>,
}

impl SmsgPeriodicAuraLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x024E;

    /// Constructs one counted periodic-aura log.
    ///
    /// # Errors
    /// Returns count-width or checked body-size errors.
    pub fn try_new(
        target: Guid,
        caster: Guid,
        spell_id: u32,
        auras: Vec<AuraLogEntry>,
    ) -> Result<Self, CombatLogError> {
        let aura_count =
            i32::try_from(auras.len()).map_err(|_| CombatLogError::LengthOverflow {
                field: "periodic-aura signed count",
            })?;
        let message = Self {
            target,
            caster,
            spell_id,
            aura_count,
            auras,
        };
        message.encoded_body_len()?;
        Ok(message)
    }

    /// Returns target GUID.
    pub const fn target(&self) -> Guid {
        self.target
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

    /// Returns raw signed count word. Nonpositive values select no aura entries.
    #[must_use]
    pub const fn aura_count(&self) -> i32 {
        self.aura_count
    }

    /// Borrows ordered aura entries.
    #[must_use]
    pub fn auras(&self) -> &[AuraLogEntry] {
        &self.auras
    }

    /// Decodes one body prefix, preserving native nonpositive-count behavior.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, selector, or count errors.
    pub fn decode_body_prefix(input: &[u8]) -> Result<(Self, usize), CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        Ok((message, reader.position()))
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let target = Guid::read_packed(reader)?;
        let caster = Guid::read_packed(reader)?;
        let spell_id = reader.read_u32_le()?;
        let aura_count = reader.read_i32_le()?;
        let count = if aura_count > 0 {
            usize::try_from(aura_count).map_err(|_| CombatLogError::LengthOverflow {
                field: "periodic-aura count",
            })?
        } else {
            0
        };
        let minimum = count.checked_mul(4).ok_or(CombatLogError::LengthOverflow {
            field: "minimum periodic-aura bytes",
        })?;
        reader.require_remaining(minimum)?;
        let mut auras = Vec::new();
        auras
            .try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            auras.push(AuraLogEntry::read(reader)?);
        }
        Ok(Self {
            target,
            caster,
            spell_id,
            aura_count,
            auras,
        })
    }

    /// Decodes one complete body and rejects bytes after native count-driven entries.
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
        let fixed = self
            .target
            .encoded_packed_len()
            .checked_add(self.caster.encoded_packed_len())
            .and_then(|length| length.checked_add(8))
            .ok_or(CombatLogError::LengthOverflow {
                field: "periodic-aura fixed fields",
            })?;
        self.auras.iter().try_fold(fixed, |length, aura| {
            length
                .checked_add(aura.encoded_len()?)
                .ok_or(CombatLogError::LengthOverflow {
                    field: "periodic-aura body",
                })
        })
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.target.write_packed(&mut writer)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_i32_le(self.aura_count)?;
        for aura in &self.auras {
            aura.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

#[derive(Clone, Copy)]
enum PayloadKind {
    Damage,
    Heal,
    Power,
    ManaLeech,
}

impl PayloadKind {
    const fn name(self) -> &'static str {
        match self {
            Self::Damage => "periodic-damage payload",
            Self::Heal => "periodic-heal payload",
            Self::Power => "periodic-power payload",
            Self::ManaLeech => "periodic-mana-leech payload",
        }
    }

    const fn payload_len(self) -> usize {
        match self {
            Self::Damage => 21,
            Self::Heal => 13,
            Self::Power => 8,
            Self::ManaLeech => 12,
        }
    }
}

fn payload_kind(aura_type: u32) -> Option<PayloadKind> {
    match aura_type {
        AuraLogEntry::PERIODIC_DAMAGE | AuraLogEntry::PERIODIC_DAMAGE_PERCENT => {
            Some(PayloadKind::Damage)
        }
        AuraLogEntry::PERIODIC_HEAL | AuraLogEntry::OBS_MOD_HEALTH => Some(PayloadKind::Heal),
        AuraLogEntry::OBS_MOD_POWER | AuraLogEntry::PERIODIC_ENERGIZE => Some(PayloadKind::Power),
        AuraLogEntry::PERIODIC_MANA_LEECH => Some(PayloadKind::ManaLeech),
        _ => None,
    }
}

fn payload_matches(kind: PayloadKind, payload: Option<AuraLogPayload>) -> bool {
    matches!(
        (kind, payload),
        (PayloadKind::Damage, Some(AuraLogPayload::Damage { .. }))
            | (PayloadKind::Heal, Some(AuraLogPayload::Heal { .. }))
            | (PayloadKind::Power, Some(AuraLogPayload::Power { .. }))
            | (
                PayloadKind::ManaLeech,
                Some(AuraLogPayload::ManaLeech { .. })
            )
    )
}

fn write_payload(writer: &mut Writer, payload: AuraLogPayload) -> Result<(), CombatLogError> {
    match payload {
        AuraLogPayload::Damage {
            damage,
            overkill,
            school,
            absorbed,
            resisted,
            critical,
        } => {
            writer.write_u32_le(damage)?;
            writer.write_u32_le(overkill)?;
            writer.write_u32_le(school)?;
            writer.write_u32_le(absorbed)?;
            writer.write_u32_le(resisted)?;
            writer.write_u8(critical)?;
        }
        AuraLogPayload::Heal {
            amount,
            overheal,
            absorbed,
            critical,
        } => {
            writer.write_u32_le(amount)?;
            writer.write_u32_le(overheal)?;
            writer.write_u32_le(absorbed)?;
            writer.write_u8(critical)?;
        }
        AuraLogPayload::Power { misc_value, amount } => {
            writer.write_u32_le(misc_value)?;
            writer.write_u32_le(amount)?;
        }
        AuraLogPayload::ManaLeech {
            misc_value,
            amount,
            multiplier,
        } => {
            writer.write_u32_le(misc_value)?;
            writer.write_u32_le(amount)?;
            writer.write_u32_le(multiplier.bits())?;
        }
    }
    Ok(())
}

fn read_payload(
    reader: &mut Reader<'_>,
    kind: PayloadKind,
) -> Result<AuraLogPayload, CombatLogError> {
    match kind {
        PayloadKind::Damage => Ok(AuraLogPayload::Damage {
            damage: reader.read_u32_le()?,
            overkill: reader.read_u32_le()?,
            school: reader.read_u32_le()?,
            absorbed: reader.read_u32_le()?,
            resisted: reader.read_u32_le()?,
            critical: reader.read_u8()?,
        }),
        PayloadKind::Heal => Ok(AuraLogPayload::Heal {
            amount: reader.read_u32_le()?,
            overheal: reader.read_u32_le()?,
            absorbed: reader.read_u32_le()?,
            critical: reader.read_u8()?,
        }),
        PayloadKind::Power => Ok(AuraLogPayload::Power {
            misc_value: reader.read_u32_le()?,
            amount: reader.read_u32_le()?,
        }),
        PayloadKind::ManaLeech => Ok(AuraLogPayload::ManaLeech {
            misc_value: reader.read_u32_le()?,
            amount: reader.read_u32_le()?,
            multiplier: F32Bits::from_bits(reader.read_u32_le()?),
        }),
    }
}
