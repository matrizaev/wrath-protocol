//! Wire message: `SMSG_BINDPOINTUPDATE` (S→C, opcode `0x0155`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Vector3;

/// `SMSG_BINDPOINTUPDATE` (0155, S→C): XYZ:f32×3, map:u32, area:u32;20 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBindpointupdate {
    position: Vector3,
    map: u32,
    area: u32,
}
impl SmsgBindpointupdate {
    /// Server opcode.
    pub const OPCODE: u16 = 0x0155;
    /// Constructs raw location metadata, without binding/content policy.
    pub const fn new(position: Vector3, map: u32, area: u32) -> Self {
        Self {
            position,
            map,
            area,
        }
    }
    /// Lossless XYZ, without orientation.
    pub const fn position(&self) -> Vector3 {
        self.position
    }
    /// Raw map ID.
    #[must_use]
    pub const fn map(&self) -> u32 {
        self.map
    }
    /// Raw area ID.
    #[must_use]
    pub const fn area(&self) -> u32 {
        self.area
    }
    /// Decodes exactly one body; caller input remains unchanged on failure.
    /// # Errors
    /// Returns vector or boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(
            Vector3::decode_le(r.take(12)?)?,
            r.read_u32_le()?,
            r.read_u32_le()?,
        ))
    }
    /// Exact body length excluding opcode/header.
    /// # Errors
    /// None; fixed20-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(20)
    }
    /// Encodes fresh output; no partial output on failure.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(20)?;
        w.write_bytes(&self.position.encode_le())?;
        w.write_u32_le(self.map)?;
        w.write_u32_le(self.area)?;
        Ok(w.finish())
    }
}
