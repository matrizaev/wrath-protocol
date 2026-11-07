//! Wire message `SMSG_SPELL_COOLDOWN` (S→C, opcode `0x0134`).

use std::collections::TryReserveError;

use super::SpellStateError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One raw spell-ID and cooldown pair in `SMSG_SPELL_COOLDOWN`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellCooldownEntry {
    spell_id: u32,
    cooldown_ms: u32,
}

impl SpellCooldownEntry {
    /// Constructs an entry without spell-catalog or timer interpretation.
    pub const fn new(spell_id: u32, cooldown_ms: u32) -> Self {
        Self {
            spell_id,
            cooldown_ms,
        }
    }

    /// Returns the raw spell identifier.
    #[must_use]
    pub const fn spell_id(self) -> u32 {
        self.spell_id
    }

    /// Returns the raw cooldown-time word.
    #[must_use]
    pub const fn cooldown_ms(self) -> u32 {
        self.cooldown_ms
    }
}

/// Server cooldown list (`SMSG_SPELL_COOLDOWN`, S→C, opcode `0x0134`).
///
/// Body layout: full u64 GUID, raw flags u8, then zero or more fixed 8-byte
/// entries (`spell_id` u32, `cooldown_ms` u32) through body end. Flags remain
/// lossless; this codec does not infer list caps from application structures.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSpellCooldown {
    guid: Guid,
    flags: u8,
    cooldowns: Vec<SpellCooldownEntry>,
}

impl SmsgSpellCooldown {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0134;

    /// Constructs a cooldown body from raw values.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(
        guid: Guid,
        flags: u8,
        cooldowns: Vec<SpellCooldownEntry>,
    ) -> Result<Self, SpellStateError> {
        Ok(Self {
            guid,
            flags,
            cooldowns,
        })
    }

    /// Returns the full GUID carried by the packet.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns every raw flags bit.
    #[must_use]
    pub const fn flags(&self) -> u8 {
        self.flags
    }

    /// Borrows cooldown entries in wire order.
    #[must_use]
    pub fn cooldowns(&self) -> &[SpellCooldownEntry] {
        &self.cooldowns
    }

    /// Decodes one complete body. Remainder must contain whole 8-byte entries.
    ///
    /// # Errors
    /// Returns typed truncation for partial entries, primitive, or allocation
    /// errors. Each complete remaining entry belongs to this message body.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let guid = Guid::read_full(reader)?;
        let flags = reader.read_u8()?;
        let remaining = reader.remaining()?;
        let remainder = remaining
            .checked_rem(8)
            .ok_or(SpellStateError::LengthOverflow {
                field: "cooldown record remainder",
            })?;
        let count = remaining
            .checked_div(8)
            .ok_or(SpellStateError::LengthOverflow {
                field: "cooldown record count",
            })?;
        if remainder != 0 {
            let complete_bytes = count
                .checked_mul(8)
                .ok_or(SpellStateError::LengthOverflow {
                    field: "cooldown record bytes",
                })?;
            let offset = reader.position().checked_add(complete_bytes).ok_or(
                SpellStateError::LengthOverflow {
                    field: "cooldown record offset",
                },
            )?;
            return Err(ReadError::Truncated {
                offset,
                needed: 8,
                remaining: remainder,
            }
            .into());
        }

        let mut cooldowns = Vec::new();
        cooldowns
            .try_reserve_exact(count)
            .map_err(|source| allocation_error("cooldowns", source))?;
        for _ in 0..count {
            cooldowns.push(SpellCooldownEntry::new(
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ));
        }
        Self::try_new(guid, flags, cooldowns)
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns a checked-size error if count multiplication or length addition
    /// overflows.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        let entries_len =
            self.cooldowns
                .len()
                .checked_mul(8)
                .ok_or(SpellStateError::LengthOverflow {
                    field: "cooldown entries",
                })?;
        8_usize
            .checked_add(1)
            .and_then(|length| length.checked_add(entries_len))
            .ok_or(SpellStateError::LengthOverflow {
                field: "spell cooldown body",
            })
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, output-allocation, or write errors; no partial
    /// buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.flags)?;
        for entry in &self.cooldowns {
            writer.write_u32_le(entry.spell_id)?;
            writer.write_u32_le(entry.cooldown_ms)?;
        }
        Ok(writer.finish())
    }
}

fn allocation_error(field: &'static str, source: TryReserveError) -> SpellStateError {
    SpellStateError::Allocation { field, source }
}
