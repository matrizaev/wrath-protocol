//! Reviewed time-skip, raw-position and client-control metadata.

use super::MovementControlError;
use super::body::packed_len;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, Vector4};

/// `SMSG_CLIENT_CONTROL_UPDATE` (0159), S→C,2–10 canonical bytes.
///
/// Packed mover GUID followed by raw zero/nonzero allow-control octet.
/// Noncanonical nonzero values survive; authorization remains caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgClientControlUpdate {
    guid: Guid,
    allow_control: u8,
}
impl SmsgClientControlUpdate {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x0159;
    /// Constructs lossless metadata, without canonicalizing the octet.
    pub const fn new(guid: Guid, allow_control: u8) -> Self {
        Self {
            guid,
            allow_control,
        }
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw allow-control octet; every nonzero value means enabled to native client.
    #[must_use]
    pub const fn allow_control(&self) -> u8 {
        self.allow_control
    }
    /// Decodes exactly one body, leaving caller state unchanged on error.
    /// # Errors
    /// Returns typed GUID, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        Ok(Self::new(Guid::read_packed(reader)?, reader.read_u8()?))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        packed_len(self.guid, 1)
    }
    /// Encodes privately reserved owned bytes; no partial output escapes.
    /// # Errors
    /// Returns typed capacity or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u8(self.allow_control)?;
        Ok(writer.finish())
    }
}

/// `CMSG_MOVE_TIME_SKIPPED` (02CE), C→S,5–13 canonical bytes.
/// Packed mover GUID then raw u32 skipped duration; no movement block.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMoveTimeSkipped {
    guid: Guid,
    duration: u32,
}
impl CmsgMoveTimeSkipped {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x02CE;
    /// Constructs independent raw GUID/duration values.
    pub const fn new(guid: Guid, duration: u32) -> Self {
        Self { guid, duration }
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw skipped duration, without timestamp plausibility checks.
    #[must_use]
    pub const fn duration(&self) -> u32 {
        self.duration
    }
    /// Decodes exactly one body; failure changes no caller state.
    /// # Errors
    /// Returns typed GUID, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_packed(&mut reader)?, reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        packed_len(self.guid, 4)
    }
    /// Encodes fresh output, exposing no partial bytes on failure.
    /// # Errors
    /// Returns typed capacity or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.duration)?;
        Ok(writer.finish())
    }
}

/// `MSG_MOVE_TIME_SKIPPED` (0319), admitted S→C only,5–13 canonical bytes.
/// Packed mover GUID then raw u32 duration, not a client02CE opcode alias.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveTimeSkipped {
    guid: Guid,
    duration: u32,
}
impl SmsgMoveTimeSkipped {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x0319;
    /// Constructs independent raw metadata.
    pub const fn new(guid: Guid, duration: u32) -> Self {
        Self { guid, duration }
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw skipped duration.
    #[must_use]
    pub const fn duration(&self) -> u32 {
        self.duration
    }
    /// Decodes exactly one body without opcode/header bytes.
    /// # Errors
    /// Returns typed GUID, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        Ok(Self::new(Guid::read_packed(reader)?, reader.read_u32_le()?))
    }
    /// Exact canonical body length.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        packed_len(self.guid, 4)
    }
    /// Encodes fresh owned bytes, preserving raw duration bits.
    /// # Errors
    /// Returns typed capacity/write failure; no partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.duration)?;
        Ok(writer.finish())
    }
}

/// `CMSG_MOVE_SET_RAW_POSITION` (00E1), C→S, exactly16 bytes.
/// Four raw f32 words in x/y/z/orientation order; no GUID, counter or map ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMoveSetRawPosition {
    position: Vector4,
}
impl CmsgMoveSetRawPosition {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00E1;
    /// Constructs without finite/range/authorization policy.
    pub const fn new(position: Vector4) -> Self {
        Self { position }
    }
    /// Raw x/y/z/orientation slots.
    pub const fn position(&self) -> Vector4 {
        self.position
    }
    /// Decodes exactly one16-byte body, changing no caller state on error.
    /// # Errors
    /// Returns typed primitive truncation/trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        Ok(Self::new(Vector4::decode_le(input)?))
    }
    /// Exact body length16, excluding opcode/header.
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(16)
    }
    /// Encodes into privately reserved output, no partial bytes escape on error.
    /// # Errors
    /// Returns typed capacity/write failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_bytes(&self.position.encode_le())?;
        Ok(writer.finish())
    }
}
