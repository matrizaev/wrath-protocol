//! Remainder-terminated spell IDs in `SMSG_DISPEL_FAILED` (`0x0262`).

use super::CombatLogError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `SMSG_DISPEL_FAILED` (`0x0262`, S→C).
///
/// Body layout: full caster GUID, full target GUID, then one or more u32 spell
/// IDs through the body boundary. Native handler reads the first ID; the
/// `AzerothCore` sender uses it as dispel spell ID and appends failed aura IDs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDispelFailed {
    caster: Guid,
    target: Guid,
    spell_ids: Vec<u32>,
}

impl SmsgDispelFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0262;

    /// Constructs one message after validating its checked encoded size.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if body-size arithmetic exceeds host width.
    pub fn try_new(
        caster: Guid,
        target: Guid,
        spell_ids: Vec<u32>,
    ) -> Result<Self, CombatLogError> {
        if spell_ids.is_empty() {
            return Err(CombatLogError::EmptyField {
                field: "dispel-failed spell IDs",
            });
        }
        Self::fixed_len(spell_ids.len())?;
        Ok(Self {
            caster,
            target,
            spell_ids,
        })
    }

    /// Returns caster GUID.
    pub const fn caster(&self) -> Guid {
        self.caster
    }

    /// Returns target GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Borrows ordered spell IDs from remainder-terminated list.
    #[must_use]
    pub fn spell_ids(&self) -> &[u32] {
        &self.spell_ids
    }

    /// Decodes one complete body; remainder must contain whole u32 values.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let caster = Guid::read_full(reader)?;
        let target = Guid::read_full(reader)?;
        reader.require_remaining(4)?;
        let remaining = reader.remaining()?;
        let count = remaining / 4;
        let remainder = remaining % 4;
        if remainder != 0 {
            let offset = reader
                .position()
                .checked_add(count.checked_mul(4).ok_or(CombatLogError::LengthOverflow {
                    field: "dispel-failed remainder offset",
                })?)
                .ok_or(CombatLogError::LengthOverflow {
                    field: "dispel-failed remainder offset",
                })?;
            return Err(ReadError::Truncated {
                offset,
                needed: 4,
                remaining: remainder,
            }
            .into());
        }
        let mut spell_ids = Vec::new();
        spell_ids
            .try_reserve_exact(count)
            .map_err(|source| ReadError::Allocation { source })?;
        for _ in 0..count {
            spell_ids.push(reader.read_u32_le()?);
        }
        Self::try_new(caster, target, spell_ids)
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        Self::fixed_len(self.spell_ids.len())
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.caster.value())?;
        writer.write_u64_le(self.target.value())?;
        for spell_id in &self.spell_ids {
            writer.write_u32_le(*spell_id)?;
        }
        Ok(writer.finish())
    }
}

impl SmsgDispelFailed {
    fn fixed_len(spell_count: usize) -> Result<usize, CombatLogError> {
        let spell_bytes = spell_count
            .checked_mul(4)
            .ok_or(CombatLogError::LengthOverflow {
                field: "dispel-failed spell bytes",
            })?;
        16_usize
            .checked_add(spell_bytes)
            .ok_or(CombatLogError::LengthOverflow {
                field: "dispel-failed body",
            })
    }
}
