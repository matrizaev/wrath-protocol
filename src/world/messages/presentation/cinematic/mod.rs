//! First-login cinematic protocol bodies.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Requests the opening cinematic (`CMSG_OPENING_CINEMATIC`, C→S,
/// opcode `0x00F9`). The reviewed native sender writes opcode without body
/// fields; `AzerothCore` has no handler and wowm has no declaration.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgOpeningCinematic;

impl CmsgOpeningCinematic {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x00F9;

    /// Decodes only an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes an empty body.
    #[must_use]
    pub fn encode_body(&self) -> Vec<u8> {
        Vec::new()
    }
}

/// Server cinematic trigger (`SMSG_TRIGGER_CINEMATIC`, S→C, opcode `0x00FA`).
///
/// Body is one raw little-endian u32 sequence ID. Named cinematic values are
/// not validity restrictions; unknown sequence IDs are preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTriggerCinematic {
    /// Raw cinematic sequence identifier.
    pub sequence_id: u32,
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
        let message = Self {
            sequence_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the sequence ID into a privately reserved output buffer.
    ///
    /// # Errors
    /// Returns an output-allocation error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.sequence_id)?;
        Ok(writer.finish())
    }
}

/// Requests next cinematic camera (`CMSG_NEXT_CINEMATIC_CAMERA`, C→S,
/// opcode `0x00FB`). Body is exactly empty.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgNextCinematicCamera;

impl CmsgNextCinematicCamera {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x00FB;

    /// Decodes only an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes an empty body.
    #[must_use]
    pub fn encode_body(&self) -> Vec<u8> {
        Vec::new()
    }
}

/// Completes or skips cinematic (`CMSG_COMPLETE_CINEMATIC`, C→S,
/// opcode `0x00FC`). Body is exactly empty.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCompleteCinematic;

impl CmsgCompleteCinematic {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x00FC;

    /// Decodes only an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes an empty body.
    #[must_use]
    pub fn encode_body(&self) -> Vec<u8> {
        Vec::new()
    }
}
