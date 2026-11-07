//! Mount-related bodies: `CMSG_MOUNTSPECIAL_ANIM` C→S `0x0171`,
//! `CMSG_CANCEL_MOUNT_AURA` C→S `0x0375`, `SMSG_NEW_TAXI_PATH` S→C `0x01AF`,
//! `SMSG_MOUNTSPECIAL_ANIM` S→C `0x0172`, and `SMSG_DISMOUNT` S→C `0x03AC`.

use super::TaxiError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `CMSG_MOUNTSPECIAL_ANIM` (C→S, 0x0171), exactly empty body.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct CmsgMountspecialAnim;
impl CmsgMountspecialAnim {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0171;
    /// Constructs the empty request.
    pub const fn new() -> Self {
        Self
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for an empty body.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(0)
    }
    /// Decodes exactly empty input.
    /// # Errors
    /// Returns a trailing-byte error for any nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }
    /// Encodes empty output without allocation.
    /// # Errors
    /// Infallible for an empty body.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        Ok(Vec::new())
    }
}

/// `CMSG_CANCEL_MOUNT_AURA` (C→S, 0x0375), exactly empty body.
/// Not interchangeable with GUID-bearing server dismount notification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct CmsgCancelMountAura;
impl CmsgCancelMountAura {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0375;
    /// Constructs the empty request.
    pub const fn new() -> Self {
        Self
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for an empty body.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(0)
    }
    /// Decodes exactly empty input.
    /// # Errors
    /// Returns a trailing-byte error for any nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }
    /// Encodes empty output without allocation.
    /// # Errors
    /// Infallible for an empty body.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        Ok(Vec::new())
    }
}

/// `SMSG_NEW_TAXI_PATH` (S→C, 0x01AF), exactly empty notification.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgNewTaxiPath;
impl SmsgNewTaxiPath {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01AF;
    /// Constructs the empty notification.
    pub const fn new() -> Self {
        Self
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for an empty body.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(0)
    }
    /// Decodes exactly empty input.
    /// # Errors
    /// Returns a trailing-byte error for any nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }
    /// Encodes empty output without allocation.
    /// # Errors
    /// Infallible for an empty body.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        Ok(Vec::new())
    }
}

/// `SMSG_MOUNTSPECIAL_ANIM` (S→C, 0x0172), full GUID, exactly 8 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgMountspecialAnim {
    guid: Guid,
}
impl SmsgMountspecialAnim {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0172;
    /// Constructs an animation notification, without gameplay validation.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }
    /// Full actor GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(8)
    }
    /// Decodes one complete body; caller input unchanged on failure.
    /// # Errors
    /// Returns GUID/truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_full(&mut reader)?);
        reader.finish()?;
        Ok(value)
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_bytes(&self.guid.to_full_bytes())?;
        Ok(writer.finish())
    }
}

/// `SMSG_DISMOUNT` (S→C, 0x03AC), packed GUID, canonical length 1..9.
/// Decoding accepts selected zero octets; encoding omits them canonically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgDismount {
    guid: Guid,
}
impl SmsgDismount {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x03AC;
    /// Constructs a notification, without gameplay validation.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }
    /// Semantic actor GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Exact canonical body size.
    /// # Errors
    /// Infallible for a GUID.
    pub fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(self.guid.encoded_packed_len())
    }
    /// Decodes one complete packed-GUID body; caller input unchanged on failure.
    /// # Errors
    /// Returns GUID/truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, TaxiError> {
        Ok(Self::new(Guid::read_packed(reader)?))
    }
    /// Encodes fresh canonical output; no partial bytes escape on failure.
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
