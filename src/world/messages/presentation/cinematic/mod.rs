//! First-login cinematic protocol bodies.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Lossless raw `u32` cinematic sequence identifier.
///
/// Values are preserved without validating client content catalogs.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct CinematicSequenceId(u32);

impl CinematicSequenceId {
    /// Constructs an identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw sequence identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Requests the opening cinematic (`CMSG_OPENING_CINEMATIC`, C→S,
/// opcode `0x00F9`). The reviewed native sender writes opcode without body
/// fields; `AzerothCore` has no handler and wowm has no declaration.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgOpeningCinematic;

impl CmsgOpeningCinematic {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x00F9;

    /// Decodes only an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(0)
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// This empty-body operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        Ok(Vec::new())
    }
}

/// Server cinematic trigger (`SMSG_TRIGGER_CINEMATIC`, S→C, opcode `0x00FA`).
///
/// Body is one little-endian `u32` cinematic sequence ID. Unknown IDs are
/// preserved and do not fail decoding.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTriggerCinematic {
    /// Cinematic sequence ID, preserving all raw `u32` values.
    pub sequence_id: CinematicSequenceId,
}

impl SmsgTriggerCinematic {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x00FA;

    /// Decodes exactly one sequence identifier.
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
            sequence_id: CinematicSequenceId::new(reader.read_u32_le()?),
        })
    }

    /// Returns exact four-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(4)
    }

    /// Encodes the sequence ID as little-endian `u32`.
    ///
    /// # Errors
    /// Returns an output-allocation error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.sequence_id.value())?;
        Ok(writer.finish())
    }
}

/// Requests the next cinematic camera (`CMSG_NEXT_CINEMATIC_CAMERA`, C→S,
/// opcode `0x00FB`). Its body is exactly empty.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgNextCinematicCamera;

impl CmsgNextCinematicCamera {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x00FB;

    /// Decodes only an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(0)
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// This empty-body operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        Ok(Vec::new())
    }
}

/// Completes or skips the cinematic (`CMSG_COMPLETE_CINEMATIC`, C→S,
/// opcode `0x00FC`). Its body is exactly empty.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCompleteCinematic;

impl CmsgCompleteCinematic {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x00FC;

    /// Decodes only an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(0)
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// This empty-body operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        Ok(Vec::new())
    }
}
