//! Pet action feedback (`SMSG_PET_ACTION_FEEDBACK`, opcode `0x02C6`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server feedback carrying one unchanged result octet.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetActionFeedback {
    feedback: u8,
}

impl SmsgPetActionFeedback {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02C6;

    /// Creates feedback with raw protocol value.
    pub const fn new(feedback: u8) -> Self {
        Self { feedback }
    }

    /// Returns raw feedback value without catalog validation.
    #[must_use]
    pub const fn feedback(&self) -> u8 {
        self.feedback
    }

    /// Decodes one complete one-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let feedback = reader.read_u8()?;
        reader.finish()?;
        Ok(Self { feedback })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(1)
    }

    /// Encodes one raw feedback octet.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.feedback)?;
        Ok(writer.finish())
    }
}
