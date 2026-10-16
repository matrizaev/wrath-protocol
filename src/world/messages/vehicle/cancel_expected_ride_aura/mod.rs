//! Wire message: `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` (S→C, opcode `0x049D`).

use super::VehicleError;
use crate::codec::reader::Reader;

/// Empty server notification to cancel an expected ride-vehicle aura.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgOnCancelExpectedRideVehicleAura;

impl SmsgOnCancelExpectedRideVehicleAura {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x049D;

    /// Constructs the empty notification.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes exactly an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, VehicleError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Exact body length, zero bytes.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, VehicleError> {
        Ok(0)
    }

    /// Encodes the empty body without allocating.
    ///
    /// # Errors
    /// This operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, VehicleError> {
        Ok(Vec::new())
    }
}
