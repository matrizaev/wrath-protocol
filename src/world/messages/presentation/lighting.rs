//! Wire message: `SMSG_OVERRIDE_LIGHT` (`0x0412`), S→C.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Light override notification (`SMSG_OVERRIDE_LIGHT`, S→C, `0x0412`).
///
/// Native receiver reads three little-endian `u32` words. The values are kept
/// raw; this codec does not validate light assets or interpret transition time.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgOverrideLight {
    /// Default light identifier.
    pub default_id: u32,
    /// Override light identifier; zero is retained as a raw value.
    pub override_id: u32,
    /// Raw transition-duration word.
    pub fade_in_time: u32,
}

impl SmsgOverrideLight {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0412;

    /// Decodes exactly three little-endian `u32` words.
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
            default_id: reader.read_u32_le()?,
            override_id: reader.read_u32_le()?,
            fade_in_time: reader.read_u32_le()?,
        })
    }

    /// Returns exact twelve-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(12)
    }

    /// Encodes all words little-endian into a complete owned body.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.default_id)?;
        writer.write_u32_le(self.override_id)?;
        writer.write_u32_le(self.fade_in_time)?;
        Ok(writer.finish())
    }
}
