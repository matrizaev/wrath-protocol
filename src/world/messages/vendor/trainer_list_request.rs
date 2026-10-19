//! Wire message: `CMSG_TRAINER_LIST` (C→S, opcode `0x01B0`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Trainer-list request (`CMSG_TRAINER_LIST`, C→S, opcode `0x01B0`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTrainerList {
    guid: Guid,
}

impl CmsgTrainerList {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01B0;

    /// Creates request containing trainer's full GUID.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }

    /// Returns trainer's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::new(reader.read_u64_le()?));
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(8)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
