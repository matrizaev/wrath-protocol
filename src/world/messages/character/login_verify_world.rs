//! Wire message: `SMSG_LOGIN_VERIFY_WORLD` (S→C, opcode 0x0236).

use super::{CharacterError, encode_with};
use crate::codec::reader::Reader;
use crate::types::{F32Bits, Vector4};

/// Server login-world verification body, opcode `0x0236` (S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLoginVerifyWorld {
    /// Raw map identifier.
    pub map: u32,
    /// Lossless x/y/z/orientation words.
    pub position: Vector4,
}
impl SmsgLoginVerifyWorld {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0236;
    /// Decodes one map word and four float words.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CharacterError> {
        Ok(Self {
            map: reader.read_u32_le()?,
            position: Vector4::new([
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
            ]),
        })
    }
    /// Returns the exact body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        20
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(20, |w| {
            w.write_u32_le(self.map)?;
            for part in self.position.components() {
                w.write_u32_le(part.bits())?;
            }
            Ok(())
        })
    }
}
