//! Wire message: `SMSG_PLAYER_VEHICLE_DATA` (S→C, opcode `0x04A7`).

use super::VehicleError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server vehicle-record update: packed target GUID followed by a raw u32 ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayerVehicleData {
    target: Guid,
    vehicle_id: u32,
}

impl SmsgPlayerVehicleData {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04A7;

    /// Constructs a vehicle-data update from lossless wire values.
    ///
    /// Every packed GUID and `u32` vehicle ID is representable; no application
    /// validation or constructor failure path is needed.
    pub const fn try_new(target: Guid, vehicle_id: u32) -> Self {
        Self { target, vehicle_id }
    }

    /// Returns the target GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Returns the exact raw vehicle record ID.
    #[must_use]
    pub const fn vehicle_id(&self) -> u32 {
        self.vehicle_id
    }

    /// Decodes exactly a packed GUID and little-endian u32.
    ///
    /// # Errors
    /// Returns truncation, packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VehicleError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, VehicleError> {
        let target = Guid::read_packed(reader)?;
        let vehicle_id = reader.read_u32_le()?;
        Ok(Self::try_new(target, vehicle_id))
    }

    /// Returns exact canonical body length.
    ///
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, VehicleError> {
        self.target
            .encoded_packed_len()
            .checked_add(4)
            .ok_or(VehicleError::Write(WriteError::LengthOverflow {
                field: "player vehicle data body",
            }))
    }

    /// Encodes packed target GUID followed by little-endian vehicle ID.
    ///
    /// # Errors
    /// Returns allocation or writing failure without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, VehicleError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.target.write_packed(&mut writer)?;
        writer.write_u32_le(self.vehicle_id)?;
        Ok(writer.finish())
    }
}
