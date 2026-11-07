//! Pet action feedback (`SMSG_PET_ACTION_FEEDBACK`, opcode `0x02C6`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server pet feedback (`SMSG_PET_ACTION_FEEDBACK`, S→C, opcode `0x02C6`).
/// Native reader consumes a raw feedback octet and a raw spell ID only for
/// feedback values 2 and 3.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetActionFeedback {
    feedback: u8,
    spell_id: Option<u32>,
}

impl SmsgPetActionFeedback {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02C6;

    /// Creates feedback with native selector-dependent spell-ID presence.
    ///
    /// # Errors
    /// Returns [`PetError::InvalidFeedbackSpellIdPresence`] unless feedback
    /// values 2 and 3 have a spell ID and all other values do not.
    pub fn try_new(feedback: u8, spell_id: Option<u32>) -> Result<Self, PetError> {
        let required = Self::requires_spell_id(feedback);
        let present = spell_id.is_some();
        if required != present {
            return Err(PetError::InvalidFeedbackSpellIdPresence {
                feedback,
                required,
                present,
            });
        }
        Ok(Self { feedback, spell_id })
    }

    /// Returns raw feedback value without catalog validation.
    #[must_use]
    pub const fn feedback(&self) -> u8 {
        self.feedback
    }

    /// Returns the raw spell ID selected by feedback values 2 and 3.
    #[must_use]
    pub const fn spell_id(&self) -> Option<u32> {
        self.spell_id
    }

    /// Decodes one complete native feedback body: one byte, plus a u32 for
    /// feedback values 2 and 3.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let feedback = reader.read_u8()?;
        let spell_id = if Self::requires_spell_id(feedback) {
            Some(reader.read_u32_le()?)
        } else {
            None
        };
        Ok(Self { feedback, spell_id })
    }

    /// Returns exact body length selected by feedback.
    ///
    /// # Errors
    /// This selector-dependent length cannot fail for a valid message.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(if self.spell_id.is_some() { 5 } else { 1 })
    }

    /// Encodes the raw feedback byte and selected spell-ID tail.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let length = if self.spell_id.is_some() { 5 } else { 1 };
        let mut writer = Writer::with_capacity(length)?;
        writer.write_u8(self.feedback)?;
        if let Some(spell_id) = self.spell_id {
            writer.write_u32_le(spell_id)?;
        }
        Ok(writer.finish())
    }

    const fn requires_spell_id(feedback: u8) -> bool {
        feedback == 2 || feedback == 3
    }
}
