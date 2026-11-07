//! Wire message `SMSG_SPELL_DELAYED` (S→C, opcode `0x01E2`).

use super::SpellCastError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server spell-delay notification (`SMSG_SPELL_DELAYED`, S→C).
///
/// Body: packed caster GUID followed by raw delay milliseconds u32. Length is
/// 5–13 bytes. Delay values are preserved without gameplay interpretation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellDelayed {
    caster: Guid,
    delay_ms: u32,
}

impl SmsgSpellDelayed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01E2;

    /// Constructs a spell-delay body.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(caster: Guid, delay_ms: u32) -> Result<Self, SpellCastError> {
        Ok(Self { caster, delay_ms })
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns raw delay milliseconds.
    #[must_use]
    pub const fn delay_ms(self) -> u32 {
        self.delay_ms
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
        let delay_ms = reader.read_u32_le()?;
        Self::try_new(caster, delay_ms)
    }

    /// Returns exact encoded length: packed GUID plus four bytes.
    ///
    /// # Errors
    /// Returns checked-size error if length arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        self.caster
            .encoded_packed_len()
            .checked_add(4)
            .ok_or(SpellCastError::LengthOverflow {
                field: "spell delayed body",
            })
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns packed-GUID or output-buffer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.delay_ms)?;
        Ok(writer.finish())
    }
}
