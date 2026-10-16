//! Taxi and mount result bodies: `SMSG_MOUNTRESULT` S→C `0x016E`,
//! `SMSG_DISMOUNTRESULT` S→C `0x016F`, and
//! `SMSG_ACTIVATETAXIREPLY` S→C `0x01AE`.

use super::TaxiError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw mount result catalog, not a layout selector. Unknown u32 values survive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct MountResult(u32);
impl MountResult {
    /// Retains all catalog bits.
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }
    /// Original catalog value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Raw dismount result catalog. Unknown u32 values select no extra fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct DismountResult(u32);
impl DismountResult {
    /// Retains all catalog bits.
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }
    /// Original catalog value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Raw taxi activation reply catalog; route eligibility is caller-owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct ActivateTaxiReply(u32);
impl ActivateTaxiReply {
    /// Retains all catalog bits.
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }
    /// Original catalog value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// `SMSG_MOUNTRESULT` (S→C, 0x016E), exactly one u32 result, no selected tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgMountresult {
    result: MountResult,
}
impl SmsgMountresult {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x016E;
    /// Constructs raw result metadata.
    pub const fn new(result: MountResult) -> Self {
        Self { result }
    }
    /// Original result catalog value.
    pub const fn result(&self) -> MountResult {
        self.result
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(4)
    }
    /// Decodes exactly one result word; caller input unchanged on failure.
    /// # Errors
    /// Returns truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::new(MountResult::from_raw(reader.read_u32_le()?));
        reader.finish()?;
        Ok(value)
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.result.raw())?;
        Ok(writer.finish())
    }
}

/// `SMSG_DISMOUNTRESULT` (S→C, 0x016F), exactly one u32 result.
/// Native Wrath receiver establishes this layout despite missing Wrath oracle codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgDismountresult {
    result: DismountResult,
}
impl SmsgDismountresult {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x016F;
    /// Constructs raw result metadata.
    pub const fn new(result: DismountResult) -> Self {
        Self { result }
    }
    /// Original result catalog value.
    pub const fn result(&self) -> DismountResult {
        self.result
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(4)
    }
    /// Decodes exactly one result word; caller input unchanged on failure.
    /// # Errors
    /// Returns truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::new(DismountResult::from_raw(reader.read_u32_le()?));
        reader.finish()?;
        Ok(value)
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.result.raw())?;
        Ok(writer.finish())
    }
}

/// `SMSG_ACTIVATETAXIREPLY` (S→C, 0x01AE), exactly one u32 reply.
/// Success and every failure have the same body size; no fare or path tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgActivatetaxireply {
    reply: ActivateTaxiReply,
}
impl SmsgActivatetaxireply {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01AE;
    /// Constructs raw reply metadata.
    pub const fn new(reply: ActivateTaxiReply) -> Self {
        Self { reply }
    }
    /// Original reply catalog value.
    pub const fn reply(&self) -> ActivateTaxiReply {
        self.reply
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(4)
    }
    /// Decodes exactly one reply word; caller input unchanged on failure.
    /// # Errors
    /// Returns truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::new(ActivateTaxiReply::from_raw(reader.read_u32_le()?));
        reader.finish()?;
        Ok(value)
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.reply.raw())?;
        Ok(writer.finish())
    }
}
