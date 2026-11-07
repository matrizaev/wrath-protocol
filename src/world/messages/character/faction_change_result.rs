//! Wire message: `SMSG_CHAR_FACTION_CHANGE` (S→C, opcode 0x04DA).

use super::{
    CharacterError, CharacterServiceResult, add_len, c_string_len, encode_with, read_c_string,
    validate_service_tail, write_c_string,
};
use crate::codec::reader::Reader;
use crate::types::{Guid, WireCString};

/// Raw success-tail values for a faction-change reply, in reply wire order.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CharacterFactionChangeDataFields {
    /// Full character GUID.
    pub character: Guid,
    /// NUL-terminated character name bytes.
    pub name: WireCString,
    /// Raw gender identifier.
    pub gender: u8,
    /// Raw skin identifier.
    pub skin_color: u8,
    /// Raw face identifier.
    pub face: u8,
    /// Raw hair-style identifier.
    pub hair_style: u8,
    /// Raw hair-color identifier.
    pub hair_color: u8,
    /// Raw facial-hair identifier.
    pub facial_hair: u8,
    /// Raw race identifier.
    pub race: u8,
}

/// Successful character faction-change reply data.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CharacterFactionChangeData {
    fields: CharacterFactionChangeDataFields,
}
impl CharacterFactionChangeData {
    /// Constructs success-only service data in server reply field order.
    pub const fn new(fields: CharacterFactionChangeDataFields) -> Self {
        Self { fields }
    }
    /// Returns the complete fields without interpreting their identifiers.
    #[must_use]
    pub const fn fields(&self) -> &CharacterFactionChangeDataFields {
        &self.fields
    }
}

/// Server faction-change result, opcode `0x04DA` (S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgCharFactionChange {
    result: CharacterServiceResult,
    success: Option<CharacterFactionChangeData>,
}
impl SmsgCharFactionChange {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04DA;
    /// Constructs a response with a consistent selected character tail.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the derived count or result-tail invariant is invalid.
    pub fn try_new(
        result: CharacterServiceResult,
        success: Option<CharacterFactionChangeData>,
    ) -> Result<Self, CharacterError> {
        validate_service_tail(result, success.is_some())?;
        Ok(Self { result, success })
    }
    /// Returns the raw result selector.
    pub const fn result(&self) -> CharacterServiceResult {
        self.result
    }
    /// Returns success data, if selected.
    #[must_use]
    pub const fn success(&self) -> Option<&CharacterFactionChangeData> {
        self.success.as_ref()
    }
    /// Decodes result and its selected success-only tail.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CharacterError> {
        let result = CharacterServiceResult::new(reader.read_u8()?);
        let success = if result.is_success() {
            Some(CharacterFactionChangeData::new(
                CharacterFactionChangeDataFields {
                    character: Guid::new(reader.read_u64_le()?),
                    name: read_c_string(reader)?,
                    gender: reader.read_u8()?,
                    skin_color: reader.read_u8()?,
                    face: reader.read_u8()?,
                    hair_style: reader.read_u8()?,
                    hair_color: reader.read_u8()?,
                    facial_hair: reader.read_u8()?,
                    race: reader.read_u8()?,
                },
            ))
        } else {
            None
        };
        Self::try_new(result, success)
    }
    /// Returns the checked exact body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        match &self.success {
            Some(data) => add_len(
                16,
                c_string_len(&data.fields.name)?,
                "SMSG_CHAR_FACTION_CHANGE",
            ),
            None => Ok(1),
        }
    }
    /// Encodes the complete result-dependent body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |w| {
            w.write_u8(self.result.value())?;
            if let Some(data) = &self.success {
                let f = &data.fields;
                w.write_u64_le(f.character.value())?;
                write_c_string(&f.name, w)?;
                w.write_u8(f.gender)?;
                w.write_u8(f.skin_color)?;
                w.write_u8(f.face)?;
                w.write_u8(f.hair_style)?;
                w.write_u8(f.hair_color)?;
                w.write_u8(f.facial_hair)?;
                w.write_u8(f.race)?;
            }
            Ok(())
        })
    }
}
