//! Wire message: `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` (C→S, opcode `0x0479`).

use super::{VehicleError, VehicleSeat};
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request to switch to a vehicle seat.
///
/// Body is packed vehicle GUID followed by one signed seat octet. Packed GUID
/// output is canonical; all seat bit patterns survive.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRequestVehicleSwitchSeat {
    vehicle: Guid,
    seat: VehicleSeat,
}

impl CmsgRequestVehicleSwitchSeat {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0479;

    /// Constructs a request from wire-valid fields.
    ///
    /// Every GUID and signed seat octet is representable; seat eligibility is
    /// caller policy, not a constructor failure condition.
    pub const fn try_new(vehicle: Guid, seat: VehicleSeat) -> Self {
        Self { vehicle, seat }
    }

    /// Returns the vehicle GUID.
    pub const fn vehicle(&self) -> Guid {
        self.vehicle
    }

    /// Returns the signed raw seat octet.
    pub const fn seat(&self) -> VehicleSeat {
        self.seat
    }

    /// Decodes exactly one packed GUID and seat octet.
    ///
    /// # Errors
    /// Returns truncation, packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VehicleError> {
        let mut reader = Reader::new(input);
        let vehicle = Guid::read_packed(&mut reader)?;
        let seat = VehicleSeat::new(i8::from_le_bytes(reader.read_array::<1>()?));
        reader.finish()?;
        Ok(Self::try_new(vehicle, seat))
    }

    /// Returns exact canonical body length.
    ///
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, VehicleError> {
        self.vehicle
            .encoded_packed_len()
            .checked_add(1)
            .ok_or(VehicleError::Write(WriteError::LengthOverflow {
                field: "vehicle seat-switch body",
            }))
    }

    /// Encodes canonical packed GUID followed by the exact seat octet.
    ///
    /// # Errors
    /// Returns allocation or writing failure without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, VehicleError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.vehicle.write_packed(&mut writer)?;
        writer.write_bytes(&self.seat.value().to_le_bytes())?;
        Ok(writer.finish())
    }
}
