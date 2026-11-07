//! Wire message: `SMSG_PLAYERBOUND` (S→C, opcode `0x0158`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `SMSG_PLAYERBOUND` (0158, S→C): full GUID:u64, area:u32;12 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayerbound {
    guid: Guid,
    area: u32,
}
impl SmsgPlayerbound {
    /// Server opcode.
    pub const OPCODE: u16 = 0x0158;
    /// Constructs independent raw binder/area metadata.
    pub const fn new(guid: Guid, area: u32) -> Self {
        Self { guid, area }
    }
    /// Full binder GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw area ID.
    #[must_use]
    pub const fn area(&self) -> u32 {
        self.area
    }
    /// Decodes exactly one body; caller input unchanged on failure.
    /// # Errors
    /// Returns GUID/boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(Guid::read_full(r)?, r.read_u32_le()?))
    }
    /// Exact body size excluding opcode/header.
    /// # Errors
    /// None; fixed12-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(12)
    }
    /// Encodes fresh output; failure exposes no partial bytes.
    /// # Errors
    /// Returns typed GUID/capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(12)?;
        w.write_bytes(&self.guid.to_full_bytes())?;
        w.write_u32_le(self.area)?;
        Ok(w.finish())
    }
}
