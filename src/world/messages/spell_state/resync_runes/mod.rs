//! `SMSG_RESYNC_RUNES` (S→C, opcode `0x0487`).

use std::collections::TryReserveError;

use super::SpellStateError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// One rune-type and passed-cooldown byte pair.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ResyncRune {
    rune_type: u8,
    passed_cooldown: u8,
}

impl ResyncRune {
    /// Constructs raw rune record.
    pub const fn new(rune_type: u8, passed_cooldown: u8) -> Self {
        Self {
            rune_type,
            passed_cooldown,
        }
    }

    /// Returns raw rune type.
    #[must_use]
    pub const fn rune_type(self) -> u8 {
        self.rune_type
    }

    /// Returns raw passed-cooldown byte.
    #[must_use]
    pub const fn passed_cooldown(self) -> u8 {
        self.passed_cooldown
    }
}

/// Rune snapshot with count-derived two-byte records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgResyncRunes {
    runes: Vec<ResyncRune>,
}

impl SmsgResyncRunes {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0487;

    /// Constructs snapshot; encoded count is derived from record list.
    ///
    /// # Errors
    ///
    /// Returns an error when record count cannot fit its native `u32` field.
    pub fn try_new(runes: Vec<ResyncRune>) -> Result<Self, SpellStateError> {
        u32::try_from(runes.len()).map_err(|_| SpellStateError::LengthOverflow {
            field: "rune record count",
        })?;
        Ok(Self { runes })
    }

    /// Borrows rune records in wire order.
    #[must_use]
    pub fn runes(&self) -> &[ResyncRune] {
        &self.runes
    }

    /// Decodes u32 count followed by exactly that many two-byte records.
    /// Count feasibility is checked before allocation or iteration.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let raw_count = reader.read_u32_le()?;
        let count = usize::try_from(raw_count).map_err(|_| SpellStateError::LengthOverflow {
            field: "rune record count conversion",
        })?;
        let required = count
            .checked_mul(2)
            .ok_or(SpellStateError::LengthOverflow {
                field: "rune record bytes",
            })?;
        let remaining = reader.remaining()?;
        if required > remaining {
            return Err(ReadError::Truncated {
                offset: reader.position(),
                needed: required,
                remaining,
            }
            .into());
        }
        let mut runes = Vec::new();
        runes
            .try_reserve_exact(count)
            .map_err(|source| allocation_error("runes", source))?;
        for _ in 0..count {
            runes.push(ResyncRune::new(reader.read_u8()?, reader.read_u8()?));
        }
        Self::try_new(runes)
    }

    /// Returns exact encoded length with checked count and size arithmetic.
    /// # Errors
    ///
    /// Returns an error if the encoded length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        u32::try_from(self.runes.len()).map_err(|_| SpellStateError::LengthOverflow {
            field: "rune record count",
        })?;
        self.runes
            .len()
            .checked_mul(2)
            .and_then(|length| length.checked_add(4))
            .ok_or(SpellStateError::LengthOverflow {
                field: "rune snapshot body",
            })
    }

    /// Encodes count and records without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let count =
            u32::try_from(self.runes.len()).map_err(|_| SpellStateError::LengthOverflow {
                field: "rune record count",
            })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for rune in &self.runes {
            writer.write_u8(rune.rune_type)?;
            writer.write_u8(rune.passed_cooldown)?;
        }
        Ok(writer.finish())
    }
}

fn allocation_error(field: &'static str, source: TryReserveError) -> SpellStateError {
    SpellStateError::Allocation { field, source }
}
