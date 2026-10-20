//! Client-reported area value (`CMSG_ZONEUPDATE`, opcode `0x01F4`).

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client-to-server area update carrying one raw u32.
///
/// This provisional contract follows the pinned `AzerothCore` reader's u32 field.
/// It preserves values without validating against an area catalog. Reviewed
/// native sender/body evidence remains unavailable; see SPEC-071 evidence notes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgZoneUpdate {
    area: u32,
}

impl CmsgZoneUpdate {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x01F4;

    /// Creates a request with the raw area word.
    pub const fn new(area: u32) -> Self {
        Self { area }
    }

    /// Returns the raw area word without catalog validation.
    #[must_use]
    pub const fn area(&self) -> u32 {
        self.area
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let area = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { area })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(4)
    }

    /// Encodes the raw area word as four little-endian bytes without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.area)?;
        Ok(writer.finish())
    }
}
