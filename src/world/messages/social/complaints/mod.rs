//! `CMSG_COMPLAIN` and `SMSG_COMPLAIN_RESULT` complaint bodies.

use super::SocialError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Mutually exclusive, selector-derived complaint tail.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ComplaintDetails {
    /// Mail complaint selector 0.
    Mail {
        /// Raw first u32 field.
        unknown1: u32,
        /// Raw mail identifier.
        mail_id: u32,
        /// Raw third u32 field.
        unknown2: u32,
    },
    /// Chat complaint selector 1.
    Chat {
        /// Raw language identifier.
        language: u32,
        /// Raw chat message type.
        message_type: u32,
        /// Raw channel identifier.
        channel_id: u32,
        /// Raw client time value in seconds.
        seconds_since_message: u32,
        /// Raw NUL-terminated chat description.
        description: WireCString,
    },
}

/// Client complaint with a full offender GUID and selector-specific tail.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgComplain {
    /// Full offender GUID.
    pub offender: Guid,
    /// Tail variant determines native selector byte.
    pub details: ComplaintDetails,
}

impl CmsgComplain {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03C7;

    /// Decodes selector, full GUID, and exactly its matching tail.
    ///
    /// # Errors
    /// Returns an unsupported-layout error retaining unknown selector bytes,
    /// truncation, allocation, primitive, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let selector = reader.read_u8()?;
        let (offender, details) = match selector {
            0 => (
                Guid::read_full(&mut reader)?,
                ComplaintDetails::Mail {
                    unknown1: reader.read_u32_le()?,
                    mail_id: reader.read_u32_le()?,
                    unknown2: reader.read_u32_le()?,
                },
            ),
            1 => (
                Guid::read_full(&mut reader)?,
                ComplaintDetails::Chat {
                    language: reader.read_u32_le()?,
                    message_type: reader.read_u32_le()?,
                    channel_id: reader.read_u32_le()?,
                    seconds_since_message: reader.read_u32_le()?,
                    description: WireCString::try_from_bytes(reader.c_string()?)?,
                },
            ),
            selector => return Err(SocialError::UnsupportedComplaintSelector { selector }),
        };
        reader.finish()?;
        Ok(Self { offender, details })
    }

    /// Returns checked complete-body length for the selected complaint branch.
    ///
    /// # Errors
    /// Returns string-size or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        match &self.details {
            ComplaintDetails::Mail { .. } => Ok(21),
            ComplaintDetails::Chat { description, .. } => 25_usize
                .checked_add(description.encoded_nul_len()?)
                .ok_or(SocialError::LengthOverflow {
                    field: "CMSG_COMPLAIN chat body",
                }),
        }
    }

    /// Encodes the selector derived from `details`, full GUID, and branch tail.
    ///
    /// # Errors
    /// Returns checked allocation, string, or writer errors without exposing
    /// partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        match &self.details {
            ComplaintDetails::Mail {
                unknown1,
                mail_id,
                unknown2,
            } => {
                writer.write_u8(0)?;
                writer.write_u64_le(self.offender.value())?;
                writer.write_u32_le(*unknown1)?;
                writer.write_u32_le(*mail_id)?;
                writer.write_u32_le(*unknown2)?;
            }
            ComplaintDetails::Chat {
                language,
                message_type,
                channel_id,
                seconds_since_message,
                description,
            } => {
                writer.write_u8(1)?;
                writer.write_u64_le(self.offender.value())?;
                writer.write_u32_le(*language)?;
                writer.write_u32_le(*message_type)?;
                writer.write_u32_le(*channel_id)?;
                writer.write_u32_le(*seconds_since_message)?;
                description.write_terminated(&mut writer)?;
            }
        }
        Ok(writer.finish())
    }
}

/// Two independent raw result bytes from `SMSG_COMPLAIN_RESULT`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgComplainResult {
    /// Raw result octet.
    pub result: u8,
    /// Raw reason octet.
    pub reason: u8,
}

impl SmsgComplainResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03C8;

    /// Decodes exactly the native two-octet response.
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
            result: reader.read_u8()?,
            reason: reader.read_u8()?,
        })
    }

    /// Returns fixed two-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        2
    }

    /// Encodes both raw result octets.
    ///
    /// # Errors
    /// Returns allocation or writer failure without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.result)?;
        writer.write_u8(self.reason)?;
        Ok(writer.finish())
    }
}
