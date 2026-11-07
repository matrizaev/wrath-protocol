//! `SMSG_HEALTH_UPDATE` (S→C, opcode `0x047F`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Unit health word update with packed GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgHealthUpdate {
    unit: Guid,
    health: u32,
}

impl SmsgHealthUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x047F;

    /// Constructs update without health-policy interpretation.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(unit: Guid, health: u32) -> Result<Self, SpellStateError> {
        Ok(Self { unit, health })
    }

    /// Returns unit GUID.
    pub const fn unit(self) -> Guid {
        self.unit
    }

    /// Returns raw health word.
    #[must_use]
    pub const fn health(self) -> u32 {
        self.health
    }

    /// Decodes packed GUID and one u32 health word.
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
        let unit = Guid::read_packed(reader)?;
        let health = reader.read_u32_le()?;
        Self::try_new(unit, health)
    }

    /// Returns canonical body length.
    /// # Errors
    ///
    /// Returns an error if the encoded length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        self.unit
            .encoded_packed_len()
            .checked_add(4)
            .ok_or(SpellStateError::LengthOverflow {
                field: "health update body",
            })
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        writer.write_u32_le(self.health)?;
        Ok(writer.finish())
    }
}
