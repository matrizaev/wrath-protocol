//! Wire message: `CMSG_DISMISS_CRITTER` (C→S, opcode `0x048D`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request to dismiss one critter (`CMSG_DISMISS_CRITTER`, `0x048D`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDismissCritter {
    critter: Guid,
}

impl CmsgDismissCritter {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x048D;

    /// Creates a dismissal request for `critter`.
    pub const fn new(critter: Guid) -> Self {
        Self { critter }
    }

    /// Returns critter GUID.
    pub const fn critter(&self) -> Guid {
        self.critter
    }

    /// Decodes one full little-endian GUID (8 bytes).
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let critter = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { critter })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(8)
    }

    /// Encodes one full little-endian GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.critter.value())?;
        Ok(writer.finish())
    }
}
