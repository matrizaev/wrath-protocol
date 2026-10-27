//! Native-evidenced low-level raid service request bodies owned by SPEC-065.

pub use self::error::LegacyServiceError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

mod error;

/// Client request `CMSG_SET_ALLOW_LOW_LEVEL_RAID1` (C→S, opcode `0x0508`).
///
/// The native `Script_SetAllowLowLevelRaid` sender writes one octet after the
/// opcode. wowdecomp calls this numeric slot `CMSG_LOW_LEVEL_RAID1`; that is a
/// source alias only, not a second runtime opcode identity. All octets are
/// preserved without asserting server acceptance of noncanonical values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetAllowLowLevelRaid1 {
    /// Raw low-level-raid setting octet.
    pub setting: u8,
}

impl CmsgSetAllowLowLevelRaid1 {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0508;

    /// Decodes exactly one raw setting octet.
    ///
    /// # Errors
    ///
    /// Returns a truncation or trailing-byte error. Input is borrowed and no
    /// caller-visible state changes on failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, LegacyServiceError> {
        let mut reader = Reader::new(input);
        let setting = reader.read_u8()?;
        reader.finish()?;
        Ok(Self { setting })
    }

    /// Returns the exact one-byte body length.
    ///
    /// # Errors
    ///
    /// This fixed-size length observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LegacyServiceError> {
        Ok(1)
    }

    /// Encodes the raw setting octet into a fresh output buffer.
    ///
    /// # Errors
    ///
    /// Returns an allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LegacyServiceError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.setting)?;
        Ok(writer.finish())
    }
}

/// Client request `CMSG_SET_ALLOW_LOW_LEVEL_RAID2` (C→S, opcode `0x0509`).
///
/// The native `Script_SetAllowLowLevelRaid` sender writes one octet after the
/// opcode. wowdecomp calls this numeric slot `CMSG_LOW_LEVEL_RAID2`; that is a
/// source alias only, not a second runtime opcode identity. All octets are
/// preserved without asserting server acceptance of noncanonical values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetAllowLowLevelRaid2 {
    /// Raw low-level-raid setting octet.
    pub setting: u8,
}

impl CmsgSetAllowLowLevelRaid2 {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0509;

    /// Decodes exactly one raw setting octet.
    ///
    /// # Errors
    ///
    /// Returns a truncation or trailing-byte error. Input is borrowed and no
    /// caller-visible state changes on failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, LegacyServiceError> {
        let mut reader = Reader::new(input);
        let setting = reader.read_u8()?;
        reader.finish()?;
        Ok(Self { setting })
    }

    /// Returns the exact one-byte body length.
    ///
    /// # Errors
    ///
    /// This fixed-size length observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LegacyServiceError> {
        Ok(1)
    }

    /// Encodes the raw setting octet into a fresh output buffer.
    ///
    /// # Errors
    ///
    /// Returns an allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LegacyServiceError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.setting)?;
        Ok(writer.finish())
    }
}
