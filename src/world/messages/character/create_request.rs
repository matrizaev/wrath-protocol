//! Wire message: `CMSG_CHAR_CREATE` (C→S, opcode 0x0036).

use super::{
    CharacterError, add_len, c_string_len, decode_with, encode_with, read_c_string, write_c_string,
};
use crate::types::WireCString;

/// Client request to create a character, opcode `0x0036` (C→S).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgCharCreate {
    fields: CmsgCharCreateFields,
}

/// Input fields for [`CmsgCharCreate`].
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgCharCreateFields {
    /// Raw NUL-terminated character name.
    pub name: WireCString,
    /// Raw race identifier.
    pub race: u8,
    /// Raw class identifier.
    pub class: u8,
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
    /// Raw outfit identifier; zero is not a wire-validity requirement.
    pub outfit_id: u8,
}

impl CmsgCharCreate {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0036;

    /// Constructs a request from validated name bytes and raw appearance values.
    pub const fn new(fields: CmsgCharCreateFields) -> Self {
        Self { fields }
    }
    /// Returns the request's fields.
    #[must_use]
    pub const fn fields(&self) -> &CmsgCharCreateFields {
        &self.fields
    }
    /// Decodes one complete body, preserving all appearance and outfit bytes.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |reader| {
            let name = read_c_string(reader)?;
            let race = reader.read_u8()?;
            let class = reader.read_u8()?;
            let gender = reader.read_u8()?;
            let skin_color = reader.read_u8()?;
            let face = reader.read_u8()?;
            let hair_style = reader.read_u8()?;
            let hair_color = reader.read_u8()?;
            let facial_hair = reader.read_u8()?;
            let outfit_id = reader.read_u8()?;
            Ok(Self::new(CmsgCharCreateFields {
                name,
                race,
                class,
                gender,
                skin_color,
                face,
                hair_style,
                hair_color,
                facial_hair,
                outfit_id,
            }))
        })
    }
    /// Returns the checked exact body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        add_len(c_string_len(&self.fields.name)?, 9, "CMSG_CHAR_CREATE")
    }
    /// Encodes this complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |writer| {
            write_c_string(&self.fields.name, writer)?;
            writer.write_u8(self.fields.race)?;
            writer.write_u8(self.fields.class)?;
            writer.write_u8(self.fields.gender)?;
            writer.write_u8(self.fields.skin_color)?;
            writer.write_u8(self.fields.face)?;
            writer.write_u8(self.fields.hair_style)?;
            writer.write_u8(self.fields.hair_color)?;
            writer.write_u8(self.fields.facial_hair)?;
            writer.write_u8(self.fields.outfit_id)?;
            Ok(())
        })
    }
}
