//! Wire message: `CMSG_RESURRECT_RESPONSE` (C→S, opcode `0x015C`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Response to a resurrection offer (`CMSG_RESURRECT_RESPONSE`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgResurrectResponse {
    guid: Guid,
    status: u8,
}

impl CmsgResurrectResponse {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x015C;

    /// Constructs a response with raw status octet.
    pub const fn new(guid: Guid, status: u8) -> Self {
        Self { guid, status }
    }

    /// Full target GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Native response octet; every value is preserved.
    #[must_use]
    pub const fn status(&self) -> u8 {
        self.status
    }

    /// Decodes one complete nine-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_full(&mut reader)?, reader.read_u8()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, DeathError> {
        Ok(9)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.status)?;
        Ok(writer.finish())
    }
}
