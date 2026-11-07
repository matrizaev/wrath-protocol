//! `SMSG_AURA_UPDATE` (S→C, opcode `0x0496`).

use super::SpellStateError;
use super::aura_update::AuraUpdate;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One aura record for one unit; uses same validated record model as full snapshots.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuraUpdate {
    unit: Guid,
    update: AuraUpdate,
}

impl SmsgAuraUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0496;

    /// Constructs one-record update.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(unit: Guid, update: AuraUpdate) -> Result<Self, SpellStateError> {
        Ok(Self { unit, update })
    }

    /// Returns unit GUID.
    pub const fn unit(self) -> Guid {
        self.unit
    }

    /// Returns aura update record.
    pub const fn update(self) -> AuraUpdate {
        self.update
    }

    /// Decodes one packed GUID and exactly one validated aura record.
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
        let update = AuraUpdate::read(reader)?;
        Self::try_new(unit, update)
    }

    /// Returns exact canonical body length.
    /// # Errors
    ///
    /// Returns an error if the encoded length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        self.unit
            .encoded_packed_len()
            .checked_add(self.update.encoded_len()?)
            .ok_or(SpellStateError::LengthOverflow {
                field: "single aura update body",
            })
    }

    /// Encodes one record without opcode or framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        self.update.write(&mut writer)?;
        Ok(writer.finish())
    }
}
