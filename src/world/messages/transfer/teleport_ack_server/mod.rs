//! Wire message: `MSG_MOVE_TELEPORT_ACK` (S→C, opcode `0x00C7`).

use super::TeleportError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// `MSG_MOVE_TELEPORT_ACK` (00C7, S→C): packed GUID, u32 counter, `MovementInfo`.
/// Canonical35..101 bytes; counter precedes every nested movement field.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveTeleportAck {
    guid: Guid,
    counter: u32,
    info: MovementInfo,
}
impl SmsgMoveTeleportAck {
    /// Server opcode.
    pub const OPCODE: u16 = 0x00C7;
    /// Moves validated nested movement and independent raw metadata.
    pub const fn new(guid: Guid, counter: u32, info: MovementInfo) -> Self {
        Self {
            guid,
            counter,
            info,
        }
    }
    /// Outer mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw movement counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Borrowed validated nested movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Decodes exactly one body, without changing caller input/state.
    /// # Errors
    /// Returns GUID, boundary or nested movement failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(
            Guid::read_packed(r)?,
            r.read_u32_le()?,
            MovementInfo::read(r)?,
        ))
    }
    /// Exact canonical body length excluding opcode/header.
    /// # Errors
    /// Returns checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(self
            .guid
            .encoded_packed_len()
            .checked_add(4)
            .and_then(|n| n.checked_add(self.info.encoded_len()))
            .ok_or(WriteError::LengthOverflow {
                field: "server teleport ACK",
            })?)
    }
    /// Encodes fresh output with canonical GUID mask; failure exposes no prefix.
    /// # Errors
    /// Returns typed GUID/movement/capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut w)?;
        w.write_u32_le(self.counter)?;
        self.info.write(&mut w)?;
        Ok(w.finish())
    }
}
