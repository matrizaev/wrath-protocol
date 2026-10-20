//! Empty client pet-info request (`CMSG_REQUEST_PET_INFO`, opcode `0x0279`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty client-to-server request asking server to refresh pet information.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRequestPetInfo;

impl CmsgRequestPetInfo {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0279;

    /// Creates an empty pet-info request.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes one complete empty body.
    ///
    /// # Errors
    /// Returns typed trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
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
