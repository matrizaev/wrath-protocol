//! Wire message `SMSG_CAST_FAILED` (S→C, opcode `0x0130`).

use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Zero, one, or two raw u32 words after `SMSG_CAST_FAILED` base fields.
///
/// Native handler reads these by available body bytes, not by validating the
/// result code. `AzerothCore` normally emits result-specific fields; codecs retain
/// words without applying those game-result semantics.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum CastFailureTail {
    /// No optional payload words.
    None,
    /// One raw little-endian u32 payload word.
    One(u32),
    /// Two raw little-endian u32 payload words in wire order.
    Two {
        /// First raw payload word.
        first: u32,
        /// Second raw payload word.
        second: u32,
    },
}

impl CastFailureTail {
    pub(crate) fn encoded_len(self) -> usize {
        match self {
            Self::None => 0,
            Self::One(_) => 4,
            Self::Two { .. } => 8,
        }
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), SpellCastError> {
        match self {
            Self::None => Ok(()),
            Self::One(value) => writer.write_u32_le(value).map_err(Into::into),
            Self::Two { first, second } => {
                writer.write_u32_le(first)?;
                writer.write_u32_le(second)?;
                Ok(())
            }
        }
    }
}

/// Server spell-cast failure (`SMSG_CAST_FAILED`, S→C, opcode `0x0130`).
///
/// Body: cast counter u8, spell ID u32, raw result u8, then zero to two
/// optional u32 words selected by remaining body bytes. Valid complete lengths
/// are 6, 10, or 14 bytes. The native-compatible base has no `multiple_casts`
/// octet; tail words remain raw rather than being coupled to result semantics.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCastFailed {
    cast_count: u8,
    spell_id: SpellId,
    result: u8,
    tail: CastFailureTail,
}

impl SmsgCastFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0130;

    /// Constructs a body while preserving raw result and payload words.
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

    /// Returns the raw cast counter.
    #[must_use]
    pub const fn cast_count(self) -> u8 {
        self.cast_count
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

    /// Returns zero, one, or two raw result-tail words.
    pub const fn tail(self) -> CastFailureTail {
        self.tail
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// Tail shape is selected by remaining bytes, matching native optional
    /// reads. A partial u32 word is malformed; bytes beyond two words trail.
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

    /// Returns exact encoded length: six-byte base plus optional tail words.
    ///
    /// # Errors
    /// Returns a checked-size error if the length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        6_usize
            .checked_add(self.tail.encoded_len())
            .ok_or(SpellCastError::LengthOverflow {
                field: "cast-failed body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.cast_count)?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u8(self.result)?;
        self.tail.write(&mut writer)?;
        Ok(writer.finish())
    }
}
