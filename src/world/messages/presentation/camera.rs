//! Wire messages: `SMSG_FORCE_DISPLAY_UPDATE` (`0x0403`) and
//! `SMSG_CAMERA_SHAKE` (`0x050A`), both S→C.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Requests a unit display refresh (`SMSG_FORCE_DISPLAY_UPDATE`, S→C, `0x0403`).
///
/// The target is encoded as a mask-prefixed packed GUID. Selected zero octets
/// are accepted by the decoder and canonicalized by the encoder.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgForceDisplayUpdate {
    /// Target unit GUID.
    pub target: Guid,
}

impl SmsgForceDisplayUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0403;

    /// Decodes one packed GUID and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns primitive read errors for a missing mask, truncated selected
    /// octets, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        Ok(Self {
            target: Guid::read_packed(reader)?,
        })
    }

    /// Returns the canonical packed-GUID body length.
    ///
    /// # Errors
    /// This length is always representable for a GUID.
    pub fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(self.target.encoded_packed_len())
    }

    /// Encodes the target as canonical mask-prefixed packed GUID bytes.
    ///
    /// # Errors
    /// Returns allocation or primitive writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.target.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Camera shake notification (`SMSG_CAMERA_SHAKE`, S→C, `0x050A`).
///
/// Body contains two little-endian `u32` words. Both remain raw; the second
/// word's application meaning is not required to preserve the wire contract.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCameraShake {
    /// Camera-shake identifier.
    pub camera_shake_id: u32,
    /// Second raw word.
    pub unknown: u32,
}

impl SmsgCameraShake {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x050A;

    /// Decodes exactly two little-endian `u32` words.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        Ok(Self {
            camera_shake_id: reader.read_u32_le()?,
            unknown: reader.read_u32_le()?,
        })
    }

    /// Returns exact eight-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(8)
    }

    /// Encodes both raw words little-endian.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.camera_shake_id)?;
        writer.write_u32_le(self.unknown)?;
        Ok(writer.finish())
    }
}
