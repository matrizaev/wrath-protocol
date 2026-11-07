//! Native server collision-height broadcast, without an acknowledgement counter.

use super::MovementControlError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::movement::info::MovementInfo;

/// `MSG_MOVE_SET_COLLISION_HGT` (0x0518), admitted S→C only.
///
/// Packed mover GUID, conditional `MovementInfo`, f32 height bits. Canonical
/// body length is 35–101 bytes. Unlike command0516 and ACK0517, no counter
/// appears. All height bits survive; physical plausibility is caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveSetCollisionHgt {
    guid: Guid,
    info: MovementInfo,
    height: F32Bits,
}

impl SmsgMoveSetCollisionHgt {
    /// Server-originated opcode; no client direction is admitted.
    pub const OPCODE: u16 = 0x0518;

    /// Constructs from mover, validated movement state and lossless height.
    /// # Errors
    /// Currently infallible; no application height or eligibility checks.
    pub const fn try_new(
        guid: Guid,
        info: MovementInfo,
        height: F32Bits,
    ) -> Result<Self, MovementControlError> {
        Ok(Self { guid, info, height })
    }

    /// Mover GUID, distinct from nested transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }

    /// Lossless height word, including signed zero and non-finite values.
    pub const fn height(&self) -> F32Bits {
        self.height
    }

    /// Decodes exactly one body; failure changes no caller state.
    /// # Errors
    /// Returns typed GUID, nested movement, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        let guid = Guid::read_packed(reader)?;
        let info = MovementInfo::read(reader).map_err(|source| MovementControlError::Movement {
            opcode: u32::from(Self::OPCODE),
            source,
        })?;
        let height = F32Bits::from_bits(reader.read_u32_le()?);
        Self::try_new(guid, info, height)
    }

    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(self
            .guid
            .encoded_packed_len()
            .checked_add(4)
            .and_then(|prefix| prefix.checked_add(self.info.encoded_len()))
            .ok_or(WriteError::LengthOverflow {
                field: "collision-height update",
            })?)
    }

    /// Encodes fresh owned output with canonical GUID packing.
    /// # Errors
    /// Returns typed reservation/write failure; no partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        self.info
            .write(&mut writer)
            .map_err(|source| MovementControlError::Movement {
                opcode: u32::from(Self::OPCODE),
                source,
            })?;
        writer.write_u32_le(self.height.bits())?;
        Ok(writer.finish())
    }
}
