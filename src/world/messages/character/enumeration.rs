//! Wire message: `SMSG_CHAR_ENUM` (S→C, opcode 0x003B).

use std::collections::TryReserveError;

use super::{
    CHARACTER_RECORD_MINIMUM_BYTES, CharacterError, CharacterRecord, add_len, encode_with,
};
use crate::codec::reader::Reader;

/// Server character-list reply, opcode `0x003B` (S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgCharEnum {
    characters: Vec<CharacterRecord>,
}
impl SmsgCharEnum {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x003B;
    /// Constructs a list if its derived count fits the native `u8` count.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the character count exceeds its `u8` wire field.
    pub fn try_new(characters: Vec<CharacterRecord>) -> Result<Self, CharacterError> {
        u8::try_from(characters.len()).map_err(|_| CharacterError::CountOverflow {
            field: "characters",
            actual: characters.len(),
            maximum: usize::from(u8::MAX),
        })?;
        Ok(Self { characters })
    }
    /// Returns character records in wire order.
    #[must_use]
    pub fn characters(&self) -> &[CharacterRecord] {
        &self.characters
    }
    /// Decodes the count and exactly that many bounded records.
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
        let count = reader.read_u8()?;
        let available = reader.remaining()?;
        let minimum = usize::from(count)
            .checked_mul(CHARACTER_RECORD_MINIMUM_BYTES)
            .ok_or(CharacterError::LengthOverflow {
                field: "character count minimum size",
            })?;
        if available < minimum {
            return Err(CharacterError::CharacterCountInfeasible {
                count,
                available,
                minimum_record_bytes: CHARACTER_RECORD_MINIMUM_BYTES,
            });
        }
        let mut characters = Vec::new();
        characters
            .try_reserve_exact(usize::from(count))
            .map_err(|source: TryReserveError| CharacterError::Allocation { source })?;
        for _ in 0..count {
            characters.push(CharacterRecord::read(reader)?);
        }
        Ok(Self { characters })
    }
    /// Returns the checked exact body size, including the derived count byte.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        let mut length = 1_usize;
        for character in &self.characters {
            length = add_len(length, character.encoded_body_len()?, "SMSG_CHAR_ENUM")?;
        }
        Ok(length)
    }
    /// Encodes the count followed by exactly 23 equipment records per character.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        let count =
            u8::try_from(self.characters.len()).map_err(|_| CharacterError::CountOverflow {
                field: "characters",
                actual: self.characters.len(),
                maximum: usize::from(u8::MAX),
            })?;
        encode_with(self.encoded_body_len()?, |writer| {
            writer.write_u8(count)?;
            for character in &self.characters {
                character.write(writer)?;
            }
            Ok(())
        })
    }
}
