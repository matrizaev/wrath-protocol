//! Wire message `MSG_CHANNEL_START` (S→C, opcode `0x0139`).

use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server channel-start event (`MSG_CHANNEL_START`, S→C, opcode `0x0139`).
///
/// Body: packed caster GUID, spell ID u32, then duration u32. Length is 9–17
/// bytes; the bidirectional `MSG` name does not establish a client direction.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChannelStart {
    caster: Guid,
    spell_id: SpellId,
    duration_ms: u32,
}

impl SmsgChannelStart {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0139;

    /// Constructs a channel-start body without gameplay validation.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(
        caster: Guid,
        spell_id: SpellId,
        duration_ms: u32,
    ) -> Result<Self, SpellCastError> {
        Ok(Self {
            caster,
            spell_id,
            duration_ms,
        })
    }

    /// Returns the caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns the raw spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns the raw channel duration in milliseconds.
    #[must_use]
    pub const fn duration_ms(self) -> u32 {
        self.duration_ms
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
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let duration_ms = reader.read_u32_le()?;
        Self::try_new(caster, spell_id, duration_ms)
    }

    /// Returns exact encoded length: packed GUID length plus eight bytes.
    ///
    /// # Errors
    /// Returns a checked-size error if the length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        self.caster
            .encoded_packed_len()
            .checked_add(8)
            .ok_or(SpellCastError::LengthOverflow {
                field: "channel start body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns packed-GUID or output-buffer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u32_le(self.duration_ms)?;
        Ok(writer.finish())
    }
}
