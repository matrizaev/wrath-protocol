//! Wire message: `CMSG_CHAR_CUSTOMIZE` (C→S, opcode 0x0473).

use super::{
    CharacterAppearanceRequestFields, CharacterError, add_len, c_string_len, decode_with,
    encode_with, read_c_string, write_c_string,
};
use crate::types::Guid;

/// Client character customization request, opcode `0x0473` (C→S).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgCharCustomize {
    fields: CharacterAppearanceRequestFields,
}
impl CmsgCharCustomize {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0473;
    /// Constructs the request from raw wire values.
    pub const fn new(fields: CharacterAppearanceRequestFields) -> Self {
        Self { fields }
    }
    /// Returns all request fields.
    #[must_use]
    pub const fn fields(&self) -> &CharacterAppearanceRequestFields {
        &self.fields
    }
    /// Decodes GUID, name, gender, then skin/color/style/facial-hair/face bytes.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self::new(CharacterAppearanceRequestFields {
                character: Guid::new(r.read_u64_le()?),
                name: read_c_string(r)?,
                gender: r.read_u8()?,
                skin_color: r.read_u8()?,
                hair_color: r.read_u8()?,
                hair_style: r.read_u8()?,
                facial_hair: r.read_u8()?,
                face: r.read_u8()?,
            }))
        })
    }
    /// Returns the checked exact body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        add_len(14, c_string_len(&self.fields.name)?, "CMSG_CHAR_CUSTOMIZE")
    }
    /// Encodes the complete body in native field order.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |w| {
            w.write_u64_le(self.fields.character.value())?;
            write_c_string(&self.fields.name, w)?;
            w.write_u8(self.fields.gender)?;
            w.write_u8(self.fields.skin_color)?;
            w.write_u8(self.fields.hair_color)?;
            w.write_u8(self.fields.hair_style)?;
            w.write_u8(self.fields.facial_hair)?;
            w.write_u8(self.fields.face)?;
            Ok(())
        })
    }
}
