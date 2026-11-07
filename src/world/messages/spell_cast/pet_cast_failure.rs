//! Wire message `SMSG_PET_CAST_FAILED` (S→C, opcode `0x0138`).

use super::{CastFailureTail, SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server pet-cast failure (`SMSG_PET_CAST_FAILED`, S→C).
///
/// Body: cast counter u8, spell ID u32, raw result u8, then zero to two raw
/// u32 words selected by remaining body bytes. Complete lengths are 6, 10, or
/// 14 bytes. Native reads optional words by remainder, not result enum.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetCastFailed {
    cast_count: u8,
    spell_id: SpellId,
    result: u8,
    tail: CastFailureTail,
}

impl SmsgPetCastFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0138;

    /// Constructs a pet-cast failure preserving raw result-tail words.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(
        cast_count: u8,
        spell_id: SpellId,
        result: u8,
        tail: CastFailureTail,
    ) -> Result<Self, SpellCastError> {
        Ok(Self {
            cast_count,
            spell_id,
            result,
            tail,
        })
    }

    /// Returns raw cast counter.
    #[must_use]
    pub const fn cast_count(self) -> u8 {
        self.cast_count
    }

    /// Returns raw spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns raw result octet.
    #[must_use]
    pub const fn result(self) -> u8 {
        self.result
    }

    /// Returns zero, one, or two raw result-tail words.
    pub const fn tail(self) -> CastFailureTail {
        self.tail
    }

    /// Decodes one complete body and rejects partial words or trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation, primitive-read, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let cast_count = reader.read_u8()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let result = reader.read_u8()?;
        let first = if reader.remaining()? == 0 {
            None
        } else {
            Some(reader.read_u32_le()?)
        };
        let second = if reader.remaining()? == 0 {
            None
        } else {
            Some(reader.read_u32_le()?)
        };
        let tail = match first {
            None => CastFailureTail::None,
            Some(first) => match second {
                None => CastFailureTail::One(first),
                Some(second) => CastFailureTail::Two { first, second },
            },
        };
        Self::try_new(cast_count, spell_id, result, tail)
    }

    /// Returns exact encoded length: six-byte base plus zero, one, or two words.
    ///
    /// # Errors
    /// Returns checked-size error if length arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        6_usize
            .checked_add(self.tail.encoded_len())
            .ok_or(SpellCastError::LengthOverflow {
                field: "pet cast-failed body",
            })
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-buffer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.cast_count)?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u8(self.result)?;
        self.tail.write(&mut writer)?;
        Ok(writer.finish())
    }
}
