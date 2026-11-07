//! Empty-body renameability notification (`SMSG_PET_RENAMEABLE`, opcode `0x0475`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty server notification that pets can be renamed.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetRenameable;

impl SmsgPetRenameable {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0475;

    /// Creates an empty notification body.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes one complete empty body.
    ///
    /// # Errors
    /// Returns typed trailing-byte errors. Native EOF policy is unproven.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(0)
    }

    /// Encodes an empty body without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
