//! Standalone sound and music notification bodies.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client standalone music notification (`0x0277`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayMusic {
    sound_id: u32,
}

impl SmsgPlayMusic {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0277;

    /// Creates a notification preserving the raw sound ID.
    pub const fn new(sound_id: u32) -> Self {
        Self { sound_id }
    }

    /// Returns raw sound ID without catalog validation.
    #[must_use]
    pub const fn sound_id(&self) -> u32 {
        self.sound_id
    }

    /// Decodes exactly one little-endian u32 sound ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self {
            sound_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns fixed four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw sound ID as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.sound_id)?;
        Ok(writer.finish())
    }
}

/// Server-to-client standalone sound notification (`0x02D2`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlaySound {
    sound_id: u32,
}

impl SmsgPlaySound {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02D2;

    /// Creates a notification preserving the raw sound ID.
    pub const fn new(sound_id: u32) -> Self {
        Self { sound_id }
    }

    /// Returns raw sound ID without catalog validation.
    #[must_use]
    pub const fn sound_id(&self) -> u32 {
        self.sound_id
    }

    /// Decodes exactly one little-endian u32 sound ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self {
            sound_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns fixed four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw sound ID as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.sound_id)?;
        Ok(writer.finish())
    }
}
