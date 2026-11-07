//! `SMSG_SPELL_BREAK_LOG` (S→C, opcode `0x014F`), native-only layout.

use std::collections::TryReserveError;

use super::SpellStateError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One native break-log repeated raw `(u32, u8)` record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellBreakLogEntry {
    word: u32,
    byte: u8,
}

impl SpellBreakLogEntry {
    /// Constructs raw record without assigning unsupported field semantics.
    pub const fn new(word: u32, byte: u8) -> Self {
        Self { word, byte }
    }

    /// Returns raw u32 record word.
    #[must_use]
    pub const fn word(self) -> u32 {
        self.word
    }

    /// Returns raw trailing byte.
    #[must_use]
    pub const fn byte(self) -> u8 {
        self.byte
    }
}

/// Native `SMSG_SPELL_BREAK_LOG` body fields in observed wire order.
///
/// Native `OnSpellDispelLog` delegates to a shared reader that consumes two
/// packed GUIDs, a raw u32/u8 pair, a u32 record count, then `count` raw
/// `(u32, u8)` records. `AzerothCore` and `wow_messages` contain no matching
/// declaration/writer; field names remain neutral where semantics are absent.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellBreakLog {
    first_guid: Guid,
    second_guid: Guid,
    word: u32,
    byte: u8,
    entries: Vec<SpellBreakLogEntry>,
}

impl SmsgSpellBreakLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x014F;

    /// Constructs native layout fields; entry count is derived from vector.
    ///
    /// # Errors
    ///
    /// Returns an error when entry count cannot fit its native `u32` field.
    pub fn try_new(
        first_guid: Guid,
        second_guid: Guid,
        word: u32,
        byte: u8,
        entries: Vec<SpellBreakLogEntry>,
    ) -> Result<Self, SpellStateError> {
        u32::try_from(entries.len()).map_err(|_| SpellStateError::LengthOverflow {
            field: "spell-break-log record count",
        })?;
        Ok(Self {
            first_guid,
            second_guid,
            word,
            byte,
            entries,
        })
    }

    /// Returns first packed GUID in native read order.
    pub const fn first_guid(&self) -> Guid {
        self.first_guid
    }

    /// Returns second packed GUID in native read order.
    pub const fn second_guid(&self) -> Guid {
        self.second_guid
    }

    /// Returns raw leading u32 word.
    #[must_use]
    pub const fn word(&self) -> u32 {
        self.word
    }

    /// Returns raw leading byte.
    #[must_use]
    pub const fn byte(&self) -> u8 {
        self.byte
    }

    /// Borrows repeated records in wire order.
    #[must_use]
    pub fn entries(&self) -> &[SpellBreakLogEntry] {
        &self.entries
    }

    /// Decodes count-bounded records; checks feasibility before allocation.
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
        let first_guid = Guid::read_packed(reader)?;
        let second_guid = Guid::read_packed(reader)?;
        let word = reader.read_u32_le()?;
        let byte = reader.read_u8()?;
        let raw_count = reader.read_u32_le()?;
        let count = usize::try_from(raw_count).map_err(|_| SpellStateError::LengthOverflow {
            field: "spell-break-log count conversion",
        })?;
        let required = count
            .checked_mul(5)
            .ok_or(SpellStateError::LengthOverflow {
                field: "spell-break-log record bytes",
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
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|source| allocation_error("spell-break-log entries", source))?;
        for _ in 0..count {
            entries.push(SpellBreakLogEntry::new(
                reader.read_u32_le()?,
                reader.read_u8()?,
            ));
        }
        Self::try_new(first_guid, second_guid, word, byte, entries)
    }

    /// Returns exact encoded length with checked count/size arithmetic.
    /// # Errors
    ///
    /// Returns an error if the encoded length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        u32::try_from(self.entries.len()).map_err(|_| SpellStateError::LengthOverflow {
            field: "spell-break-log record count",
        })?;
        let records = self
            .entries
            .len()
            .checked_mul(5)
            .ok_or(SpellStateError::LengthOverflow {
                field: "spell-break-log record bytes",
            })?;
        self.first_guid
            .encoded_packed_len()
            .checked_add(self.second_guid.encoded_packed_len())
            .and_then(|length| length.checked_add(9))
            .and_then(|length| length.checked_add(records))
            .ok_or(SpellStateError::LengthOverflow {
                field: "spell-break-log body",
            })
    }

    /// Encodes native layout without opcode or frame header.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let count =
            u32::try_from(self.entries.len()).map_err(|_| SpellStateError::LengthOverflow {
                field: "spell-break-log record count",
            })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.first_guid.write_packed(&mut writer)?;
        self.second_guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.word)?;
        writer.write_u8(self.byte)?;
        writer.write_u32_le(count)?;
        for entry in &self.entries {
            writer.write_u32_le(entry.word)?;
            writer.write_u8(entry.byte)?;
        }
        Ok(writer.finish())
    }
}

fn allocation_error(field: &'static str, source: TryReserveError) -> SpellStateError {
    SpellStateError::Allocation { field, source }
}
