//! Wire message `MSG_CHANNEL_UPDATE` (S→C, opcode `0x013A`).

use super::SpellCastError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server channel-update event (`MSG_CHANNEL_UPDATE`, S→C, opcode `0x013A`).
///
/// Body: packed caster GUID followed by raw remaining-time u32 milliseconds.
/// Length is 5–13 bytes; no client-to-server direction is inferred.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChannelUpdate {
    caster: Guid,
    remaining_ms: u32,
}

impl SmsgChannelUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x013A;

    /// Constructs a channel-update body without gameplay validation.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(caster: Guid, remaining_ms: u32) -> Result<Self, SpellCastError> {
        Ok(Self {
            caster,
            remaining_ms,
        })
    }

    /// Returns the caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns the raw remaining channel time in milliseconds.
    #[must_use]
    pub const fn remaining_ms(self) -> u32 {
        self.remaining_ms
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
        let remaining_ms = reader.read_u32_le()?;
        Self::try_new(caster, remaining_ms)
    }

    /// Returns exact encoded length: packed GUID length plus four bytes.
    ///
    /// # Errors
    /// Returns a checked-size error if the length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellCastError> {
        self.caster
            .encoded_packed_len()
            .checked_add(4)
            .ok_or(SpellCastError::LengthOverflow {
                field: "channel update body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns packed-GUID or output-buffer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.caster.write_packed(&mut writer)?;
        writer.write_u32_le(self.remaining_ms)?;
        Ok(writer.finish())
    }
}
