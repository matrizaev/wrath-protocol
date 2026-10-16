//! Wire message: `CMSG_REQUEST_VEHICLE_EXIT` (C→S, opcode `0x0476`).

use super::VehicleError;
use crate::codec::reader::Reader;

/// Empty client request to exit a vehicle.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRequestVehicleExit;

impl CmsgRequestVehicleExit {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0476;

    /// Constructs the empty request.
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

    /// Encodes empty owned output without allocation.
    ///
    /// # Errors
    /// This operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, VehicleError> {
        Ok(Vec::new())
    }
}
