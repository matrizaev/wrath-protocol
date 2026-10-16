//! Wire message: `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` (C→S, opcode `0x049B`).

use super::{VehicleError, VehicleSeat};
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// Client vehicle-seat change carrying mover state and optional accessory.
///
/// Body order: packed vehicle GUID, shared `MovementInfo`, packed accessory
/// GUID, signed seat octet. No seat, ownership, or eligibility policy is
/// imposed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgChangeSeatsOnControlledVehicle {
    vehicle: Guid,
    info: MovementInfo,
    accessory: Guid,
    seat: VehicleSeat,
}

impl CmsgChangeSeatsOnControlledVehicle {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x049B;

    /// Constructs a change request from wire-valid fields.
    ///
    /// GUIDs, `MovementInfo`, and every signed seat octet are representable;
    /// no gameplay validation or constructor failure path is needed.
    pub const fn try_new(
        vehicle: Guid,
        info: MovementInfo,
        accessory: Guid,
        seat: VehicleSeat,
    ) -> Self {
        Self {
            vehicle,
            info,
            accessory,
            seat,
        }
    }

    /// Returns the vehicle GUID.
    pub const fn vehicle(&self) -> Guid {
        self.vehicle
    }

    /// Returns validated movement data.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }

    /// Returns the accessory GUID; zero has no special codec meaning.
    pub const fn accessory(&self) -> Guid {
        self.accessory
    }

    /// Returns the signed raw seat octet.
    pub const fn seat(&self) -> VehicleSeat {
        self.seat
    }

    /// Decodes exactly one complete vehicle-change body.
    ///
    /// # Errors
    /// Returns truncation, packed-GUID, nested movement, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VehicleError> {
        let mut reader = Reader::new(input);
        let vehicle = Guid::read_packed(&mut reader)?;
        let info = MovementInfo::read(&mut reader).map_err(|source| VehicleError::Movement {
            opcode: Self::OPCODE,
            source,
        })?;
        let accessory = Guid::read_packed(&mut reader)?;
        let seat = VehicleSeat::new(i8::from_le_bytes(reader.read_array::<1>()?));
        reader.finish()?;
        Ok(Self::try_new(vehicle, info, accessory, seat))
    }

    /// Returns exact canonical body length.
    ///
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, VehicleError> {
        self.vehicle
            .encoded_packed_len()
            .checked_add(self.info.encoded_len())
            .and_then(|length| length.checked_add(self.accessory.encoded_packed_len()))
            .and_then(|length| length.checked_add(1))
            .ok_or(VehicleError::Write(WriteError::LengthOverflow {
                field: "controlled vehicle seat-change body",
            }))
    }

    /// Encodes canonical GUIDs and the validated movement record.
    ///
    /// # Errors
    /// Returns allocation, writing, or nested movement errors; no partial output
    /// escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VehicleError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.vehicle.write_packed(&mut writer)?;
        self.info
            .write(&mut writer)
            .map_err(|source| VehicleError::Movement {
                opcode: Self::OPCODE,
                source,
            })?;
        self.accessory.write_packed(&mut writer)?;
        writer.write_bytes(&self.seat.value().to_le_bytes())?;
        Ok(writer.finish())
    }
}
