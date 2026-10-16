//! Wire message: `CMSG_WORLD_TELEPORT` (C→S, opcode `0x0008`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Vector4;

/// `CMSG_WORLD_TELEPORT` (0008, C→S), exactly32 bytes.
/// u32 milliseconds/map, raw u64 metadata, four float words XYZO.
/// Native writer uses zero metadata; AC's24-byte reader omits that field.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgWorldTeleport {
    time: u32,
    map: u32,
    unknown: u64,
    position: Vector4,
}
impl CmsgWorldTeleport {
    /// Client opcode.
    pub const OPCODE: u32 = 0x0008;
    /// Constructs independent raw wire metadata and coordinates.
    pub const fn new(time: u32, map: u32, unknown: u64, position: Vector4) -> Self {
        Self {
            time,
            map,
            unknown,
            position,
        }
    }
    /// Raw milliseconds.
    #[must_use]
    pub const fn time(&self) -> u32 {
        self.time
    }
    /// Raw map ID, without DBC validation.
    #[must_use]
    pub const fn map(&self) -> u32 {
        self.map
    }
    /// Uninterpreted64-bit metadata; not forced to zero.
    #[must_use]
    pub const fn unknown(&self) -> u64 {
        self.unknown
    }
    /// Lossless XYZO words.
    pub const fn position(&self) -> Vector4 {
        self.position
    }
    /// Decodes exactly one body; input unchanged on failure.
    /// # Errors
    /// Returns typed boundary or vector errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let v = Self::new(
            r.read_u32_le()?,
            r.read_u32_le()?,
            r.read_u64_le()?,
            Vector4::decode_le(r.take(16)?)?,
        );
        r.finish()?;
        Ok(v)
    }
    /// Exact body size excluding opcode/header.
    /// # Errors
    /// None; fixed32-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(32)
    }
    /// Encodes fresh owned bytes; no partial output on error.
    /// # Errors
    /// Returns checked capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(32)?;
        w.write_u32_le(self.time)?;
        w.write_u32_le(self.map)?;
        w.write_u64_le(self.unknown)?;
        w.write_bytes(&self.position.encode_le())?;
        Ok(w.finish())
    }
}
