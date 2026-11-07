//! Pet-dismissal sound notification (`SMSG_PET_DISMISS_SOUND`, opcode `0x0325`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Vector3};

/// Server notification carrying sound/model identifier and raw position floats.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetDismissSound {
    sound_id: u32,
    position: Vector3,
}

impl SmsgPetDismissSound {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0325;

    /// Creates a dismissal sound notification.
    pub const fn new(sound_id: u32, position: Vector3) -> Self {
        Self { sound_id, position }
    }

    /// Returns the raw sound/model identifier word.
    #[must_use]
    pub const fn sound_id(&self) -> u32 {
        self.sound_id
    }

    /// Returns lossless position components in x/y/z wire order.
    pub const fn position(&self) -> Vector3 {
        self.position
    }

    /// Decodes one complete 16-byte body.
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
        let sound_id = reader.read_u32_le()?;
        let position = Vector3::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        Ok(Self { sound_id, position })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(16)
    }

    /// Encodes the identifier and lossless x/y/z words without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_u32_le(self.sound_id)?;
        for component in self.position.components() {
            writer.write_u32_le(component.bits())?;
        }
        Ok(writer.finish())
    }
}
