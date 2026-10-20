//! Provisional empty-body server notification (`SMSG_PET_BROKEN`, opcode `0x02AF`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty body for `SMSG_PET_BROKEN`.
///
/// This provisional layout follows pinned wowm's empty declaration. The native
/// registered handler performs no body reads, but does not establish EOF policy;
/// `AzerothCore` registers no server send path for this message.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetBroken;

impl SmsgPetBroken {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02AF;

    /// Creates an empty notification body.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes one complete empty body.
    ///
    /// # Errors
    /// Returns typed trailing-byte errors. Native EOF policy is not established.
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
