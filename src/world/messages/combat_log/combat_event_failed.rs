//! Fixed fields read by the native `SMSG_COMBAT_EVENT_FAILED` handler.

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `SMSG_COMBAT_EVENT_FAILED` (`0x0261`, S→C).
///
/// Native build-12340 handler reads two packed GUIDs followed by one u32.
/// Field semantics are not established by either pinned message source, so
/// preserve the final word without assigning gameplay meaning.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCombatEventFailed {
    guid1: Guid,
    guid2: Guid,
    unknown: u32,
}

impl SmsgCombatEventFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0261;

    /// Constructs the native-observed fixed layout.
    pub const fn new(guid1: Guid, guid2: Guid, unknown: u32) -> Self {
        Self {
            guid1,
            guid2,
            unknown,
        }
    }

    /// Returns first packed GUID.
    pub const fn guid1(self) -> Guid {
        self.guid1
    }

    /// Returns second packed GUID.
    pub const fn guid2(self) -> Guid {
        self.guid2
    }

    /// Returns unclassified raw u32.
    #[must_use]
    pub const fn unknown(self) -> u32 {
        self.unknown
    }

    /// Decodes one complete native-observed body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        Ok(Self::new(
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
            reader.read_u32_le()?,
        ))
    }

    /// Returns exact body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if packed-field size arithmetic overflows.
    pub fn encoded_body_len(self) -> Result<usize, CombatLogError> {
        self.guid1
            .encoded_packed_len()
            .checked_add(self.guid2.encoded_packed_len())
            .and_then(|length| length.checked_add(4))
            .ok_or(CombatLogError::LengthOverflow {
                field: "combat-event-failed body",
            })
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or byte-writing errors.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid1.write_packed(&mut writer)?;
        self.guid2.write_packed(&mut writer)?;
        writer.write_u32_le(self.unknown)?;
        Ok(writer.finish())
    }
}
