//! Wire message: `MSG_MOVE_TELEPORT_ACK` (C→S, opcode `0x00C7`).

use super::TeleportError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `MSG_MOVE_TELEPORT_ACK` (00C7, C→S): packed GUID, counter:u32, time:u32.
/// Canonical9..17 bytes; unlike server direction, contains no `MovementInfo`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveTeleportAckClient {
    guid: Guid,
    counter: u32,
    time: u32,
}
impl MsgMoveTeleportAckClient {
    /// Client opcode.
    pub const OPCODE: u32 = 0x00C7;
    /// Constructs independent metadata without ACK matching/session policy.
    pub const fn new(guid: Guid, counter: u32, time: u32) -> Self {
        Self {
            guid,
            counter,
            time,
        }
    }
    /// Acknowledging mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw movement counter, preceding timestamp.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Raw millisecond timestamp.
    #[must_use]
    pub const fn time(&self) -> u32 {
        self.time
    }
    /// Decodes exactly one standard build12340 client ACK; input unchanged.
    /// # Errors
    /// Returns GUID or body-boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let v = Self::new(
            Guid::read_packed(&mut r)?,
            r.read_u32_le()?,
            r.read_u32_le()?,
        );
        r.finish()?;
        Ok(v)
    }
    /// Exact canonical body length without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(self
            .guid
            .encoded_packed_len()
            .checked_add(8)
            .ok_or(WriteError::LengthOverflow {
                field: "client teleport ACK",
            })?)
    }
    /// Encodes fresh owned output with canonical GUID mask; no partial output.
    /// # Errors
    /// Returns typed GUID/capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut w)?;
        w.write_u32_le(self.counter)?;
        w.write_u32_le(self.time)?;
        Ok(w.finish())
    }
}
