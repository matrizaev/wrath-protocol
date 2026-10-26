//! `CMSG_GM_REPORT_LAG` (C→S, opcode `0x0502`).

use super::super::GameMasterError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Vector3};

/// Client lag report containing raw category, map, and position words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGmReportLag {
    /// Raw transmitted lag category; caller-side adjustments are not applied here.
    pub lag_type: u32,
    /// Raw map identifier.
    pub map: u32,
    /// Position float words in x/y/z order.
    pub position: Vector3,
}

impl CmsgGmReportLag {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0502;

    /// Decodes the fixed 20-byte body while preserving float bits.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let message = Self {
            lag_type: reader.read_u32_le()?,
            map: reader.read_u32_le()?,
            position: Vector3::new([
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
            ]),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns fixed body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        20
    }

    /// Encodes exact raw scalar and float words.
    ///
    /// # Errors
    /// Returns allocation or writer failure without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.lag_type)?;
        writer.write_u32_le(self.map)?;
        for component in self.position.components() {
            writer.write_u32_le(component.bits())?;
        }
        Ok(writer.finish())
    }
}
