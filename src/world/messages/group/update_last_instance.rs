//! Last saved-instance map notification (`SMSG_UPDATE_LAST_INSTANCE`, `0x0320`).

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server update containing one unrestricted raw map identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUpdateLastInstance {
    /// Raw little-endian map identifier.
    pub map_id: u32,
}

impl SmsgUpdateLastInstance {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0320;

    /// Decodes exactly one raw map-ID word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        Ok(Self {
            map_id: reader.read_u32_le()?,
        })
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes raw map-ID word.
    ///
    /// # Errors
    /// Returns output-allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.map_id)?;
        Ok(writer.finish())
    }
}
