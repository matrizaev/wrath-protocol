//! Wire message `SMSG_SPELL_FAILED_OTHER` (S→C, opcode `0x02A6`).

use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server notification that another unit's cast failed (`0x02A6`, S→C).
///
/// Body: packed caster GUID, raw extra-cast count u8, spell ID u32, and raw
/// result u8. Length is 7–15 bytes, including the packed-GUID mask.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellFailedOther {
    caster: Guid,
    extra_casts: u8,
    spell_id: SpellId,
    result: u8,
}

impl SmsgSpellFailedOther {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02A6;

    /// Constructs a notification while preserving all raw scalar values.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(
        caster: Guid,
        extra_casts: u8,
        spell_id: SpellId,
        result: u8,
    ) -> Result<Self, SpellCastError> {
        Ok(Self {
            caster,
            extra_casts,
            spell_id,
            result,
        })
    }

    /// Returns the caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns the raw extra-cast count.
    #[must_use]
    pub const fn extra_casts(self) -> u8 {
        self.extra_casts
    }

    /// Returns the raw spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns the raw result octet.
    #[must_use]
    pub const fn result(self) -> u8 {
        self.result
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed read or packed-GUID errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let caster = Guid::read_packed(reader)?;
        let extra_casts = reader.read_u8()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let result = reader.read_u8()?;
        Self::try_new(caster, extra_casts, spell_id, result)
    }

    /// Returns exact encoded length: packed GUID length plus six bytes.
    ///
    /// # Errors
    /// Returns a checked-size error if the length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        self.caster
            .encoded_packed_len()
            .checked_add(6)
            .ok_or(SpellCastError::LengthOverflow {
                field: "spell failed other body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns packed-GUID or output-buffer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u8(self.extra_casts)?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}
