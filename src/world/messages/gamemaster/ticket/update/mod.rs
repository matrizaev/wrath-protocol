//! `CMSG_GMTICKET_UPDATETEXT` (C→S, opcode `0x0207`).

use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;
use crate::world::messages::gamemaster::GameMasterError;

/// Client ticket-text update containing one raw NUL-terminated string.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgGmTicketUpdateText {
    /// Replacement ticket text, excluding its wire NUL terminator.
    pub message: WireCString,
}

impl CmsgGmTicketUpdateText {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0207;

    /// Decodes exactly one raw NUL-terminated string.
    ///
    /// # Errors
    /// Returns truncation, invalid-string, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let message = Self {
            message: WireCString::try_from_bytes(reader.c_string()?)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length, including the final NUL.
    ///
    /// # Errors
    /// Returns a checked string-length failure if NUL-inclusive size overflows.
    pub fn encoded_body_len(&self) -> Result<usize, GameMasterError> {
        Ok(self.message.encoded_nul_len()?)
    }

    /// Encodes the raw NUL-terminated string.
    ///
    /// # Errors
    /// Returns checked allocation or writer failure without exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_bytes(self.message.as_bytes())?;
        writer.write_u8(0)?;
        Ok(writer.finish())
    }
}
