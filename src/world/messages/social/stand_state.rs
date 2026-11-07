//! Client stand-state request and server stand-state update bodies.

use super::SocialError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client stand-state request (`CMSG_STANDSTATECHANGE`, C→S, opcode `0x0101`).
///
/// Body contains one raw little-endian u32 state value. The codec does not
/// apply gameplay-accepted state restrictions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgStandStateChange {
    /// Raw state value.
    pub animation_state: u32,
}

impl CmsgStandStateChange {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0101;

    /// Decodes exactly one raw u32 state.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            animation_state: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw state into privately reserved output.
    ///
    /// # Errors
    /// Returns an output-allocation error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.animation_state)?;
        Ok(writer.finish())
    }
}

/// Server stand-state update (`SMSG_STANDSTATE_UPDATE`, S→C, opcode `0x029D`).
///
/// Body contains one raw u8 state value. Unknown state values remain preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgStandStateUpdate {
    /// Raw state octet.
    pub state: u8,
}

impl SmsgStandStateUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x029D;

    /// Decodes exactly one raw state octet.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        Ok(Self {
            state: reader.read_u8()?,
        })
    }

    /// Returns exact one-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes the raw state into privately reserved output.
    ///
    /// # Errors
    /// Returns an output-allocation error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.state)?;
        Ok(writer.finish())
    }
}
