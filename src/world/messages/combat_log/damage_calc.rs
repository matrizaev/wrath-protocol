//! Native-observed diagnostic `SMSG_DAMAGE_CALC_LOG` body (`0x027C`).

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// One diagnostic entry: capped text bytes, raw terminator, selector, and two floats.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct DamageCalcLogEntry {
    text: Vec<u8>,
    raw_terminator: u8,
    selector: u32,
    value1: F32Bits,
    value2: F32Bits,
}

impl DamageCalcLogEntry {
    /// Maximum text content bytes copied by native helper before it advances
    /// over one additional, unvalidated terminator byte.
    pub const MAX_TEXT_CONTENT_LEN: usize = 30;

    /// Constructs one entry, preserving text, raw terminator, and float bits.
    ///
    /// Text shorter than the native 30-byte cap must have a NUL terminator.
    /// At exactly 30 content bytes, native advances over one additional byte
    /// without validating it; preserve that byte as `raw_terminator`.
    ///
    /// # Errors
    /// Returns `LengthLimit` for over-cap text, `EmbeddedNul` for embedded NUL,
    /// or `InvalidStringTerminator` when shorter text has a nonzero terminator.
    pub fn try_new(
        text: Vec<u8>,
        raw_terminator: u8,
        selector: u32,
        value1: F32Bits,
        value2: F32Bits,
    ) -> Result<Self, CombatLogError> {
        if text.contains(&0) {
            return Err(CombatLogError::EmbeddedNul {
                field: "damage-calc text",
            });
        }
        if text.len() > Self::MAX_TEXT_CONTENT_LEN {
            return Err(CombatLogError::LengthLimit {
                field: "damage-calc text content",
                actual: text.len(),
                maximum: Self::MAX_TEXT_CONTENT_LEN,
            });
        }
        if text.len() < Self::MAX_TEXT_CONTENT_LEN && raw_terminator != 0 {
            return Err(CombatLogError::InvalidStringTerminator {
                field: "damage-calc text",
            });
        }
        Ok(Self {
            text,
            raw_terminator,
            selector,
            value1,
            value2,
        })
    }

    /// Borrows raw text bytes without the NUL terminator.
    #[must_use]
    pub fn text(&self) -> &[u8] {
        &self.text
    }

    /// Returns the consumed terminator byte without imposing NUL semantics at
    /// the 30-byte native content cap.
    #[must_use]
    pub const fn raw_terminator(&self) -> u8 {
        self.raw_terminator
    }

    /// Returns raw u32 selector.
    #[must_use]
    pub const fn selector(&self) -> u32 {
        self.selector
    }

    /// Returns raw first float bits.
    pub const fn value1(&self) -> F32Bits {
        self.value1
    }

    /// Returns raw second float bits.
    pub const fn value2(&self) -> F32Bits {
        self.value2
    }

    fn encoded_len(&self) -> Result<usize, CombatLogError> {
        self.text
            .len()
            .checked_add(13)
            .ok_or(CombatLogError::LengthOverflow {
                field: "damage-calc entry",
            })
    }

    fn write(&self, writer: &mut Writer) -> Result<(), CombatLogError> {
        writer.write_bytes(&self.text)?;
        writer.write_u8(self.raw_terminator)?;
        writer.write_u32_le(self.selector)?;
        writer.write_u32_le(self.value1.bits())?;
        writer.write_u32_le(self.value2.bits())?;
        Ok(())
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let (text_bytes, raw_terminator) =
            reader.c_string_with_content_limit(Self::MAX_TEXT_CONTENT_LEN)?;
        let mut text = Vec::new();
        text.try_reserve_exact(text_bytes.len())
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        text.extend_from_slice(text_bytes);
        Self::try_new(
            text,
            raw_terminator,
            reader.read_u32_le()?,
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        )
    }
}

/// `SMSG_DAMAGE_CALC_LOG` (`0x027C`, S→C).
///
/// Header fields other than GUIDs remain raw because no matching pinned source
/// assigns semantics. Native handler reads two full GUIDs and three u32 words,
/// then a counted sequence of diagnostic entries.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDamageCalcLog {
    guid1: Guid,
    guid2: Guid,
    unknown1: u32,
    unknown2: u32,
    entry_count: i32,
    entries: Vec<DamageCalcLogEntry>,
}

impl SmsgDamageCalcLog {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x027C;

    /// Constructs one native-observed diagnostic body.
    ///
    /// # Errors
    /// Returns count-width or checked body-size errors.
    pub fn try_new(
        guid1: Guid,
        guid2: Guid,
        unknown1: u32,
        unknown2: u32,
        entries: Vec<DamageCalcLogEntry>,
    ) -> Result<Self, CombatLogError> {
        let entry_count =
            i32::try_from(entries.len()).map_err(|_| CombatLogError::LengthOverflow {
                field: "damage-calc signed entry count",
            })?;
        let message = Self {
            guid1,
            guid2,
            unknown1,
            unknown2,
            entry_count,
            entries,
        };
        message.encoded_body_len()?;
        Ok(message)
    }

    /// Returns first full GUID.
    pub const fn guid1(&self) -> Guid {
        self.guid1
    }

    /// Returns second full GUID.
    pub const fn guid2(&self) -> Guid {
        self.guid2
    }

    /// Returns first unclassified raw header word.
    #[must_use]
    pub const fn unknown1(&self) -> u32 {
        self.unknown1
    }

    /// Returns second unclassified raw header word.
    #[must_use]
    pub const fn unknown2(&self) -> u32 {
        self.unknown2
    }

    /// Returns raw signed entry-count word. Nonpositive values select no entries.
    #[must_use]
    pub const fn entry_count(&self) -> i32 {
        self.entry_count
    }

    /// Borrows ordered diagnostic entries.
    #[must_use]
    pub fn entries(&self) -> &[DamageCalcLogEntry] {
        &self.entries
    }

    /// Decodes one body prefix, preserving native nonpositive-count behavior.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, capped-string, or count errors.
    pub fn decode_body_prefix(input: &[u8]) -> Result<(Self, usize), CombatLogError> {
        let mut reader = Reader::new(input);
        let guid1 = Guid::read_full(&mut reader)?;
        let guid2 = Guid::read_full(&mut reader)?;
        let unknown1 = reader.read_u32_le()?;
        let unknown2 = reader.read_u32_le()?;
        let entry_count = reader.read_i32_le()?;
        let count = if entry_count > 0 {
            usize::try_from(entry_count).map_err(|_| CombatLogError::LengthOverflow {
                field: "damage-calc entry count",
            })?
        } else {
            0
        };
        let minimum = count
            .checked_mul(13)
            .ok_or(CombatLogError::LengthOverflow {
                field: "minimum damage-calc entry bytes",
            })?;
        reader.require_remaining(minimum)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            entries.push(DamageCalcLogEntry::read(&mut reader)?);
        }
        let consumed = reader.position();
        Ok((
            Self {
                guid1,
                guid2,
                unknown1,
                unknown2,
                entry_count,
                entries,
            },
            consumed,
        ))
    }

    /// Decodes one complete body and rejects bytes after native count-driven entries.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, capped-string, count, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let (message, consumed) = Self::decode_body_prefix(input)?;
        let mut reader = Reader::new(input);
        reader.take(consumed)?;
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if count or body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        self.entries.iter().try_fold(28_usize, |length, entry| {
            length
                .checked_add(entry.encoded_len()?)
                .ok_or(CombatLogError::LengthOverflow {
                    field: "damage-calc body",
                })
        })
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid1.value())?;
        writer.write_u64_le(self.guid2.value())?;
        writer.write_u32_le(self.unknown1)?;
        writer.write_u32_le(self.unknown2)?;
        writer.write_i32_le(self.entry_count)?;
        for entry in &self.entries {
            entry.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
