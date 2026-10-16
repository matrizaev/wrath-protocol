//! Wire message: `CMSG_DISMISS_CONTROLLED_VEHICLE` (C→S, opcode `0x046D`).

use super::VehicleError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// Client movement dismissal: packed mover GUID followed by `MovementInfo`.
///
/// The body uses shared movement's 30–88-byte conditional record. Decoding
/// proves wire structure only; vehicle and movement eligibility remain caller
/// policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDismissControlledVehicle {
    mover: Guid,
    info: MovementInfo,
}

impl CmsgDismissControlledVehicle {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x046D;

    /// Constructs the reviewed body from wire-valid fields.
    ///
    /// Every `Guid` and `MovementInfo` value is already representable, so no
    /// additional validation or failure path is needed.
    pub const fn try_new(mover: Guid, info: MovementInfo) -> Self {
        Self { mover, info }
    }

    /// Returns the mover GUID.
    pub const fn mover(&self) -> Guid {
        self.mover
    }

    /// Returns validated movement data.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }

    /// Decodes exactly one packed-GUID and movement body.
    ///
    /// # Errors
    /// Returns truncation, primitive, nested movement, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VehicleError> {
        let mut reader = Reader::new(input);
        let mover = Guid::read_packed(&mut reader)?;
        let info = MovementInfo::read(&mut reader).map_err(|source| VehicleError::Movement {
            opcode: Self::OPCODE,
            source,
        })?;
        reader.finish()?;
        Ok(Self::try_new(mover, info))
    }

    /// Returns exact canonical body length.
    ///
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, VehicleError> {
        self.mover
            .encoded_packed_len()
            .checked_add(self.info.encoded_len())
            .ok_or(VehicleError::Write(WriteError::LengthOverflow {
                field: "dismiss controlled vehicle body",
            }))
    }

    /// Encodes into privately reserved output; no partial bytes escape on error.
    ///
    /// # Errors
    /// Returns allocation, writing, or nested movement errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, VehicleError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.mover.write_packed(&mut writer)?;
        self.info
            .write(&mut writer)
            .map_err(|source| VehicleError::Movement {
                opcode: Self::OPCODE,
                source,
            })?;
        Ok(writer.finish())
    }
}
