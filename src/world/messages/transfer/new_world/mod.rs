//! Wire message: `SMSG_NEW_WORLD` (S→C, opcode `0x003E`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Vector4;

/// `SMSG_NEW_WORLD` (003E, S→C): map:u32 then XYZO float words,20 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgNewWorld {
    map: u32,
    position: Vector4,
}
impl SmsgNewWorld {
    /// Server opcode.
    pub const OPCODE: u16 = 0x003E;
    /// Constructs raw map/coordinate metadata without application validation.
    pub const fn new(map: u32, position: Vector4) -> Self {
        Self { map, position }
    }
    /// Raw map ID.
    #[must_use]
    pub const fn map(&self) -> u32 {
        self.map
    }
    /// Lossless XYZO.
    pub const fn position(&self) -> Vector4 {
        self.position
    }
    /// Decodes exactly one body, leaving input unchanged on failure.
    /// # Errors
    /// Returns boundary or vector failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(
            r.read_u32_le()?,
            Vector4::decode_le(r.take(16)?)?,
        ))
    }
    /// Exact body size without opcode/header.
    /// # Errors
    /// None; fixed20-byte body.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(20)
    }
    /// Encodes fresh output; failure exposes no partial bytes.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(20)?;
        w.write_u32_le(self.map)?;
        w.write_bytes(&self.position.encode_le())?;
        Ok(w.finish())
    }
}
