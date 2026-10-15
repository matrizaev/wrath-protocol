//! Wire message: `CMSG_CHAR_RENAME` (C→S, opcode 0x02C7).

use super::{
    CharacterError, add_len, c_string_len, decode_with, encode_with, read_c_string, write_c_string,
};
use crate::types::{Guid, WireCString};

/// Client character rename request, opcode `0x02C7` (C→S).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgCharRename {
    character: Guid,
    new_name: WireCString,
}
impl CmsgCharRename {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02C7;
    /// Constructs a rename request.
    pub const fn new(character: Guid, new_name: WireCString) -> Self {
        Self {
            character,
            new_name,
        }
    }
    /// Returns the complete character GUID.
    pub const fn character(&self) -> Guid {
        self.character
    }
    /// Returns raw new-name bytes.
    #[must_use]
    pub const fn new_name(&self) -> &WireCString {
        &self.new_name
    }
    /// Decodes a full GUID and NUL-terminated name.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self::new(Guid::new(r.read_u64_le()?), read_c_string(r)?))
        })
    }
    /// Returns the checked exact body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        add_len(8, c_string_len(&self.new_name)?, "CMSG_CHAR_RENAME")
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |w| {
            w.write_u64_le(self.character.value())?;
            write_c_string(&self.new_name, w)
        })
    }
}
