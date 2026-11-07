//! Wire message: `SMSG_BINDER_CONFIRM` (S→C, opcode `0x02EB`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `SMSG_BINDER_CONFIRM` (02EB, S→C): full GUID only, exactly8 bytes.
/// Native and AC agree; pinned reference's extra area word is incorrect.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBinderConfirm {
    guid: Guid,
}
impl SmsgBinderConfirm {
    /// Server opcode.
    pub const OPCODE: u16 = 0x02EB;
    /// Constructs raw binder metadata without interaction/session policy.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }
    /// Full binder GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Decodes exactly one body; appended area is rejected, not an optional tail.
    /// # Errors
    /// Returns GUID or boundary failures; caller input is unchanged.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(Guid::read_full(r)?))
    }
    /// Exact body length excluding opcode/header.
    /// # Errors
    /// None; fixed8-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(8)
    }
    /// Encodes fresh output, without partial bytes on failure.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(8)?;
        w.write_bytes(&self.guid.to_full_bytes())?;
        Ok(w.finish())
    }
}
