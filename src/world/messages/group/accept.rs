//! Client group-accept request body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client group-accept request (`CMSG_GROUP_ACCEPT`, C→S, opcode `0x0072`).
///
/// The body contains one raw little-endian `u32` roles value. All bits are
/// preserved; this codec does not interpret role eligibility.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupAccept {
    /// Raw roles word, including unknown bits.
    pub roles: u32,
}

impl CmsgGroupAccept {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0072;

    /// Decodes exactly one raw roles word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            roles: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes raw roles into privately reserved output.
    ///
    /// # Errors
    /// Returns an output-allocation error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.roles)?;
        Ok(writer.finish())
    }
}
