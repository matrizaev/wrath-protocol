//! Wire message: `CMSG_BINDER_ACTIVATE` (C→S, opcode `0x01B5`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `CMSG_BINDER_ACTIVATE` (01B5, C→S): full GUID, exactly8 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBinderActivate {
    guid: Guid,
}
impl CmsgBinderActivate {
    /// Client opcode.
    pub const OPCODE: u32 = 0x01B5;
    /// Constructs raw binder identity, without eligibility checks.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }
    /// Full binder GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Decodes exactly one body; caller input unchanged on failure.
    /// # Errors
    /// Returns GUID or boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let v = Self::new(Guid::read_full(&mut r)?);
        r.finish()?;
        Ok(v)
    }
    /// Exact body size excluding opcode/header.
    /// # Errors
    /// None; fixed8-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(8)
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(8)?;
        w.write_bytes(&self.guid.to_full_bytes())?;
        Ok(w.finish())
    }
}
