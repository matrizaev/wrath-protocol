//! Wire message: `SMSG_CHAR_RENAME` (S→C, opcode 0x02C8).

use super::{
    CharacterError, CharacterServiceResult, add_len, c_string_len, encode_with, read_c_string,
    validate_service_tail, write_c_string,
};
use crate::codec::reader::Reader;
use crate::types::{Guid, WireCString};

/// Successful rename reply fields.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CharacterRenameData {
    character: Guid,
    new_name: WireCString,
}
impl CharacterRenameData {
    /// Constructs success-only rename data.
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
    /// Returns raw name bytes excluding NUL.
    #[must_use]
    pub const fn new_name(&self) -> &WireCString {
        &self.new_name
    }
}

/// Server character rename result, opcode `0x02C8` (S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgCharRename {
    result: CharacterServiceResult,
    success: Option<CharacterRenameData>,
}
impl SmsgCharRename {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02C8;
    /// Constructs a response, requiring success data exactly when result is zero.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the derived count or result-tail invariant is invalid.
    pub fn try_new(
        result: CharacterServiceResult,
        success: Option<CharacterRenameData>,
    ) -> Result<Self, CharacterError> {
        validate_service_tail(result, success.is_some())?;
        Ok(Self { result, success })
    }
    /// Returns the lossless result selector.
    pub const fn result(&self) -> CharacterServiceResult {
        self.result
    }
    /// Returns the success-only character data, when selected.
    #[must_use]
    pub const fn success(&self) -> Option<&CharacterRenameData> {
        self.success.as_ref()
    }
    /// Decodes the result-dependent body.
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
            Some(CharacterRenameData::new(
                Guid::new(reader.read_u64_le()?),
                read_c_string(reader)?,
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
            Some(data) => add_len(9, c_string_len(&data.new_name)?, "SMSG_CHAR_RENAME"),
            None => Ok(1),
        }
    }
    /// Encodes result and its selected success-only tail.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |w| {
            w.write_u8(self.result.value())?;
            if let Some(data) = &self.success {
                w.write_u64_le(data.character.value())?;
                write_c_string(&data.new_name, w)?;
            }
            Ok(())
        })
    }
}
