//! Wire message: `MSG_MOVE_TELEPORT` (S→C, opcode `0x00C5`).

use super::TeleportError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// `MSG_MOVE_TELEPORT` (00C5, S→C): packed mover GUID then `MovementInfo`.
/// Canonical31..97 bytes; no counter/speed tail or guessed client echo.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveTeleport {
    guid: Guid,
    info: MovementInfo,
}
impl SmsgMoveTeleport {
    /// Server opcode.
    pub const OPCODE: u16 = 0x00C5;
    /// Moves validated nested movement and independent mover identity.
    pub const fn new(guid: Guid, info: MovementInfo) -> Self {
        Self { guid, info }
    }
    /// Outer mover GUID, distinct from nested transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Validated nested movement, borrowed without cloning.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Decodes exactly one body; no caller input/state mutation on failure.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(Guid::read_packed(r)?, MovementInfo::read(r)?))
    }
    /// Exact canonical body length excluding opcode/header.
    /// # Errors
    /// Returns checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(self
            .guid
            .encoded_packed_len()
            .checked_add(self.info.encoded_len())
            .ok_or(WriteError::LengthOverflow {
                field: "server teleport",
            })?)
    }
    /// Encodes fresh owned bytes; no partial output escapes on failure.
    /// # Errors
    /// Returns GUID/movement/capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut w)?;
        self.info.write(&mut w)?;
        Ok(w.finish())
    }
}
