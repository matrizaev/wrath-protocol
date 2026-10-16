//! Wire message: `CMSG_PLAYER_VEHICLE_ENTER` (C→S, opcode `0x04A8`).

use super::VehicleError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request naming a player-controlled vehicle by full GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPlayerVehicleEnter {
    vehicle: Guid,
}

impl CmsgPlayerVehicleEnter {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04A8;

    /// Constructs the request from a lossless full GUID.
    ///
    /// Every GUID is representable; vehicle eligibility is caller policy, not
    /// a constructor failure condition.
    pub const fn try_new(vehicle: Guid) -> Self {
        Self { vehicle }
    }

    /// Returns the complete vehicle GUID.
    pub const fn vehicle(&self) -> Guid {
        self.vehicle
    }

    /// Decodes exactly one full little-endian GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VehicleError> {
        let mut reader = Reader::new(input);
        let value = Self::try_new(Guid::new(reader.read_u64_le()?));
        reader.finish()?;
        Ok(value)
    }

    /// Exact body length, eight bytes.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, VehicleError> {
        Ok(8)
    }

    /// Encodes the full GUID as eight little-endian bytes.
    ///
    /// # Errors
    /// Returns allocation or writing failure without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, VehicleError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.vehicle.value())?;
        Ok(writer.finish())
    }
}
