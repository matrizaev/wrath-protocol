//! Wire message: `CMSG_CHAR_RACE_CHANGE` (C→S, opcode 0x04F8).

use super::{
    CharacterError, CharacterFactionChangeFields, add_len, c_string_len, decode_with, encode_with,
    read_c_string, write_c_string,
};
use crate::types::Guid;

/// Client character race-change request, opcode `0x04F8` (C→S).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgCharRaceChange {
    fields: CharacterFactionChangeFields,
}
impl CmsgCharRaceChange {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04F8;
    /// Constructs a distinct race-change request with raw wire values.
    pub const fn new(fields: CharacterFactionChangeFields) -> Self {
        Self { fields }
    }
    /// Returns all request fields.
    #[must_use]
    pub const fn fields(&self) -> &CharacterFactionChangeFields {
        &self.fields
    }
    /// Decodes its complete raw body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self::new(CharacterFactionChangeFields {
                character: Guid::new(r.read_u64_le()?),
                name: read_c_string(r)?,
                gender: r.read_u8()?,
                skin_color: r.read_u8()?,
                hair_color: r.read_u8()?,
                hair_style: r.read_u8()?,
                facial_hair: r.read_u8()?,
                face: r.read_u8()?,
                race: r.read_u8()?,
            }))
        })
    }
    /// Returns the checked exact body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        add_len(
            15,
            c_string_len(&self.fields.name)?,
            "CMSG_CHAR_RACE_CHANGE",
        )
    }
    /// Encodes the complete body in race-change field order.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |w| {
            let f = &self.fields;
            w.write_u64_le(f.character.value())?;
            write_c_string(&f.name, w)?;
            w.write_u8(f.gender)?;
            w.write_u8(f.skin_color)?;
            w.write_u8(f.hair_color)?;
            w.write_u8(f.hair_style)?;
            w.write_u8(f.facial_hair)?;
            w.write_u8(f.face)?;
            w.write_u8(f.race)?;
            Ok(())
        })
    }
}
