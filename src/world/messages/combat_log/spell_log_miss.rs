//! Spell miss log with native per-target debug-float extension (`0x024B`).

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// One full-GUID target record in `SMSG_SPELLLOGMISS`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellLogMissTarget {
    target: Guid,
    miss_info: u8,
    debug_values: Option<[F32Bits; 2]>,
}

impl SpellLogMissTarget {
    /// Creates one target record while retaining miss selector and float bits.
    pub const fn new(target: Guid, miss_info: u8, debug_values: Option<[F32Bits; 2]>) -> Self {
        Self {
            target,
            miss_info,
            debug_values,
        }
    }

    /// Returns target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Returns raw miss selector.
    #[must_use]
    pub const fn miss_info(self) -> u8 {
        self.miss_info
    }

    /// Returns optional raw debug floats selected by the parent message's nonzero flag.
    #[must_use]
    pub const fn debug_values(self) -> Option<[F32Bits; 2]> {
        self.debug_values
    }
}

/// Construction fields for `SMSG_SPELLLOGMISS`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellLogMissFields {
    /// Raw spell identifier.
    pub spell_id: u32,
    /// Caster full GUID.
    pub caster: Guid,
    /// Raw debug selector; any nonzero byte selects two f32 words per target.
    pub unknown1: u8,
    /// Ordered full-GUID miss records.
    pub targets: Vec<SpellLogMissTarget>,
}

/// `SMSG_SPELLLOGMISS` (`0x024B`, S→C).
///
/// Native reads a full caster GUID, raw u8 selector, u32 target count, then
/// full-GUID target/miss pairs. A nonzero selector adds two raw f32 words to
/// every target record. The count is derived from the owned target list.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellLogMiss(SpellLogMissFields);

impl SmsgSpellLogMiss {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x024B;

    /// Constructs a message after checking native conditional target fields.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when a target's debug words disagree
    /// with whether `unknown1` is zero.
    pub fn try_new(fields: SpellLogMissFields) -> Result<Self, CombatLogError> {
        let expected = fields.unknown1 != 0;
        for target in &fields.targets {
            if expected != target.debug_values.is_some() {
                return Err(CombatLogError::ConditionalFieldMismatch {
                    field: "spell-miss target debug values",
                    selector: u32::from(fields.unknown1),
                    expected,
                    present: target.debug_values.is_some(),
                });
            }
        }
        wire_count(fields.targets.len())?;
        Ok(Self(fields))
    }

    /// Borrows validated message fields.
    #[must_use]
    pub const fn fields(&self) -> &SpellLogMissFields {
        &self.0
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// Count feasibility is checked against the remaining input before reserve
    /// or iteration. Debug bytes are selected by any nonzero `unknown1` value.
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
        let spell_id = reader.read_u32_le()?;
        let caster = Guid::read_full(reader)?;
        let unknown1 = reader.read_u8()?;
        let count_word = reader.read_u32_le()?;
        let count = usize::try_from(count_word).map_err(|_| CombatLogError::LengthOverflow {
            field: "spell-miss target count",
        })?;
        let minimum_record = if unknown1 == 0 { 9_usize } else { 17_usize };
        let minimum_bytes =
            count
                .checked_mul(minimum_record)
                .ok_or(CombatLogError::LengthOverflow {
                    field: "minimum spell-miss target bytes",
                })?;
        reader.require_remaining(minimum_bytes)?;

        let mut targets = Vec::new();
        targets
            .try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            let target = Guid::read_full(reader)?;
            let miss_info = reader.read_u8()?;
            let debug_values = if unknown1 == 0 {
                None
            } else {
                Some([
                    F32Bits::from_bits(reader.read_u32_le()?),
                    F32Bits::from_bits(reader.read_u32_le()?),
                ])
            };
            targets.push(SpellLogMissTarget::new(target, miss_info, debug_values));
        }
        Self::try_new(SpellLogMissFields {
            spell_id,
            caster,
            unknown1,
            targets,
        })
    }

    /// Returns exact encoded body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if count or body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        wire_count(self.0.targets.len())?;
        let mut length = 17_usize;
        for target in &self.0.targets {
            length = checked_add(length, 9, "spell-miss target record")?;
            if target.debug_values.is_some() {
                length = checked_add(length, 8, "spell-miss target debug floats")?;
            }
        }
        Ok(length)
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let count = wire_count(self.0.targets.len())?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.0.spell_id)?;
        writer.write_u64_le(self.0.caster.value())?;
        writer.write_u8(self.0.unknown1)?;
        writer.write_u32_le(count)?;
        for target in &self.0.targets {
            writer.write_u64_le(target.target.value())?;
            writer.write_u8(target.miss_info)?;
            if let Some(values) = target.debug_values {
                writer.write_u32_le(values[0].bits())?;
                writer.write_u32_le(values[1].bits())?;
            }
        }
        Ok(writer.finish())
    }
}

fn wire_count(count: usize) -> Result<u32, CombatLogError> {
    u32::try_from(count).map_err(|_| CombatLogError::LengthOverflow {
        field: "spell-miss target count",
    })
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, CombatLogError> {
    total
        .checked_add(amount)
        .ok_or(CombatLogError::LengthOverflow { field })
}
