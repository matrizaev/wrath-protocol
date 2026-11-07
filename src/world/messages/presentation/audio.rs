//! Standalone sound and music notification bodies.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Lossless raw `u32` sound-kit identifier.
///
/// This is distinct from object-sound IDs and does not validate a client catalog.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct SoundKitId(u32);

impl SoundKitId {
    /// Constructs an identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw sound-kit identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Server-to-client standalone music notification
/// (`SMSG_PLAY_MUSIC`, S→C, opcode `0x0277`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayMusic {
    /// Raw sound-kit identifier.
    pub sound_id: SoundKitId,
}

impl SmsgPlayMusic {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0277;

    /// Decodes exactly one little-endian `u32` sound-kit ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        Ok(Self {
            sound_id: SoundKitId::new(reader.read_u32_le()?),
        })
    }

    /// Returns fixed four-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(4)
    }

    /// Encodes the raw sound-kit ID as little-endian `u32`.
    ///
    /// # Errors
    /// Returns an output-allocation error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.sound_id.value())?;
        Ok(writer.finish())
    }
}

/// Server-to-client standalone sound notification
/// (`SMSG_PLAY_SOUND`, S→C, opcode `0x02D2`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlaySound {
    /// Raw sound-kit identifier.
    pub sound_id: SoundKitId,
}

impl SmsgPlaySound {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02D2;

    /// Decodes exactly one little-endian `u32` sound-kit ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        Ok(Self {
            sound_id: SoundKitId::new(reader.read_u32_le()?),
        })
    }

    /// Returns fixed four-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(4)
    }

    /// Encodes the raw sound-kit ID as little-endian `u32`.
    ///
    /// # Errors
    /// Returns an output-allocation error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.sound_id.value())?;
        Ok(writer.finish())
    }
}
