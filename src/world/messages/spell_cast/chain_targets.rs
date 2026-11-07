//! Wire message `SMSG_SPELL_UPDATE_CHAIN_TARGETS` (S→C, opcode `0x0330`).

use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server chain-target update (`SMSG_SPELL_UPDATE_CHAIN_TARGETS`, S→C).
///
/// Body: full caster GUID u64, spell ID u32, target count u32, then that many
/// full GUIDs. Count is checked against remaining bytes before allocation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellUpdateChainTargets {
    caster: Guid,
    spell_id: SpellId,
    targets: Vec<Guid>,
}

impl SmsgSpellUpdateChainTargets {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0330;

    /// Constructs a chain-target update.
    ///
    /// # Errors
    /// Returns `CountTooLarge` when target count cannot fit native u32 prefix.
    pub fn try_new(
        caster: Guid,
        spell_id: SpellId,
        targets: Vec<Guid>,
    ) -> Result<Self, SpellCastError> {
        u32::try_from(targets.len()).map_err(|_| SpellCastError::CountTooLarge {
            field: "chain targets",
            count: targets.len(),
        })?;
        Ok(Self {
            caster,
            spell_id,
            targets,
        })
    }

    /// Returns caster GUID.
    pub const fn caster(&self) -> Guid {
        self.caster
    }

    /// Returns spell identifier.
    pub const fn spell_id(&self) -> SpellId {
        self.spell_id
    }

    /// Borrows target GUIDs in wire order.
    #[must_use]
    pub fn targets(&self) -> &[Guid] {
        &self.targets
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// The u32 count is multiplied with checked arithmetic and its full byte
    /// region is validated before allocating the target vector.
    ///
    /// # Errors
    /// Returns typed truncation, count, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let caster = Guid::read_full(reader)?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let count = reader.read_u32_le()?;
        let count = usize::try_from(count).map_err(|_| SpellCastError::LengthOverflow {
            field: "chain-target count conversion",
        })?;
        let targets_len = count.checked_mul(8).ok_or(SpellCastError::LengthOverflow {
            field: "chain-target byte length",
        })?;
        let target_bytes = reader.take(targets_len)?;
        let mut target_reader = Reader::new(target_bytes);
        let mut targets = Vec::new();
        targets
            .try_reserve_exact(count)
            .map_err(|source| SpellCastError::Allocation {
                field: "chain targets",
                source,
            })?;
        for _ in 0..count {
            targets.push(Guid::read_full(&mut target_reader)?);
        }
        target_reader.finish()?;
        Ok(Self {
            caster,
            spell_id,
            targets,
        })
    }

    /// Returns exact encoded body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns count or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        let count =
            u32::try_from(self.targets.len()).map_err(|_| SpellCastError::CountTooLarge {
                field: "chain targets",
                count: self.targets.len(),
            })?;
        let count = usize::try_from(count).map_err(|_| SpellCastError::LengthOverflow {
            field: "chain-target count conversion",
        })?;
        count
            .checked_mul(8)
            .and_then(|targets_len| targets_len.checked_add(16))
            .ok_or(SpellCastError::LengthOverflow {
                field: "chain-target body",
            })
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns count, size, or output-buffer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.caster.value())?;
        writer.write_u32_le(self.spell_id.value())?;
        let count =
            u32::try_from(self.targets.len()).map_err(|_| SpellCastError::CountTooLarge {
                field: "chain targets",
                count: self.targets.len(),
            })?;
        writer.write_u32_le(count)?;
        for target in &self.targets {
            writer.write_u64_le(target.value())?;
        }
        Ok(writer.finish())
    }
}
