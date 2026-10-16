//! Wire message: `CMSG_CONTROLLER_EJECT_PASSENGER` (C→S, opcode `0x04A9`).

use super::VehicleError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request to eject a passenger identified by full GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgControllerEjectPassenger {
    player: Guid,
}

impl CmsgControllerEjectPassenger {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04A9;

    /// Constructs the request from a lossless full GUID.
    ///
    /// Every GUID is representable; passenger eligibility is caller policy,
    /// not a constructor failure condition.
    pub const fn try_new(player: Guid) -> Self {
        Self { player }
    }

    /// Returns the complete passenger GUID.
    pub const fn player(&self) -> Guid {
        self.player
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
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }
}
