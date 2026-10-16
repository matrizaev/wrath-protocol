use super::MonsterMovementError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// `CMSG_MOVE_SPLINE_DONE` (02C9, C→S): packed mover GUID, `MovementInfo`, u32 counter.
///
/// Canonical length35..101 bytes. Counter follows all selected `MovementInfo` tails.
/// Pinned `wow_messages` incorrectly omits outer GUID. No ACK matching/taxi policy.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMoveSplineDone {
    guid: Guid,
    info: MovementInfo,
    counter: u32,
}
impl CmsgMoveSplineDone {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x02C9;
    /// Constructs from validated movement and independent raw metadata.
    pub const fn new(guid: Guid, info: MovementInfo, counter: u32) -> Self {
        Self {
            guid,
            info,
            counter,
        }
    }
    /// Mover GUID, distinct from optional nested transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Validated nested movement record.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }
    /// Raw spline counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }
    /// Decodes exactly one body, leaving input/caller state unchanged on failure.
    /// # Errors
    /// Returns typed primitive, movement or boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, MonsterMovementError> {
        let mut reader = Reader::new(input);
        let value = Self::new(
            Guid::read_packed(&mut reader)?,
            MovementInfo::read(&mut reader)?,
            reader.read_u32_le()?,
        );
        reader.finish()?;
        Ok(value)
    }
    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MonsterMovementError> {
        Ok(self
            .guid
            .encoded_packed_len()
            .checked_add(self.info.encoded_len())
            .and_then(|n| n.checked_add(4))
            .ok_or(WriteError::LengthOverflow {
                field: "spline done",
            })?)
    }
    /// Encodes fresh owned output; no partial output exposed on failure.
    /// # Errors
    /// Returns typed capacity, movement or write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, MonsterMovementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        self.info.write(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        Ok(writer.finish())
    }
}
