//! Wire message: `SMSG_REALM_SPLIT` (S→C, opcode 0x038B).

use super::{
    CharacterError, add_len, c_string_len, decode_with, encode_with, read_c_string, write_c_string,
};
use crate::types::WireCString;

/// Server realm-split status body, opcode `0x038B` (S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgRealmSplit {
    realm_id: u32,
    state: u32,
    split_date: WireCString,
}
impl SmsgRealmSplit {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x038B;
    /// Constructs a split notification from raw values.
    pub const fn new(realm_id: u32, state: u32, split_date: WireCString) -> Self {
        Self {
            realm_id,
            state,
            split_date,
        }
    }
    /// Returns the realm identifier.
    #[must_use]
    pub const fn realm_id(&self) -> u32 {
        self.realm_id
    }
    /// Returns the raw state selector.
    #[must_use]
    pub const fn state(&self) -> u32 {
        self.state
    }
    /// Returns the split-date bytes excluding NUL.
    #[must_use]
    pub const fn split_date(&self) -> &WireCString {
        &self.split_date
    }
    /// Decodes the two words followed by a NUL-terminated date.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self::new(
                r.read_u32_le()?,
                r.read_u32_le()?,
                read_c_string(r)?,
            ))
        })
    }
    /// Returns the checked exact body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        add_len(8, c_string_len(&self.split_date)?, "SMSG_REALM_SPLIT")
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |w| {
            w.write_u32_le(self.realm_id)?;
            w.write_u32_le(self.state)?;
            write_c_string(&self.split_date, w)
        })
    }
}
