//! Taxi request bodies: `CMSG_TAXINODE_STATUS_QUERY` C→S `0x01AA`,
//! `CMSG_TAXIQUERYAVAILABLENODES` C→S `0x01AC`, `CMSG_ENABLETAXI` C→S
//! `0x0493`, and `CMSG_SET_TAXI_BENCHMARK_MODE` C→S `0x0389`.

use super::TaxiError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `CMSG_TAXINODE_STATUS_QUERY` (C→S, 0x01AA), exactly one full GUID (8 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct CmsgTaxinodeStatusQuery {
    guid: Guid,
}
impl CmsgTaxinodeStatusQuery {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01AA;
    /// Constructs a query without NPC eligibility checks.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }
    /// Full queried GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(8)
    }
    /// Decodes one complete body; errors leave caller input unchanged.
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

/// `CMSG_TAXIQUERYAVAILABLENODES` (C→S, 0x01AC), full GUID, exactly 8 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct CmsgTaxiqueryavailablenodes {
    guid: Guid,
}
impl CmsgTaxiqueryavailablenodes {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01AC;
    /// Constructs a query without NPC eligibility checks.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }
    /// Full queried GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(8)
    }
    /// Decodes one complete body; errors leave caller input unchanged.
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

/// `CMSG_ENABLETAXI` (C→S, 0x0493), full GUID, exactly 8 bytes.
/// Distinct opcode from querying available nodes, despite equal body shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct CmsgEnabletaxi {
    guid: Guid,
}
impl CmsgEnabletaxi {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0493;
    /// Constructs a request without NPC eligibility checks.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }
    /// Full source NPC GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(8)
    }
    /// Decodes one complete body; errors leave caller input unchanged.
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

/// `CMSG_SET_TAXI_BENCHMARK_MODE` (C→S, 0x0389), one raw mode octet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct CmsgSetTaxiBenchmarkMode {
    mode: u8,
}
impl CmsgSetTaxiBenchmarkMode {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0389;
    /// Retains raw mode. Zero/nonzero policy belongs to caller.
    pub const fn new(mode: u8) -> Self {
        Self { mode }
    }
    /// Original mode octet.
    #[must_use]
    pub const fn mode(&self) -> u8 {
        self.mode
    }
    /// Exact body size.
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(1)
    }
    /// Decodes exactly one octet; errors leave caller input unchanged.
    /// # Errors
    /// Returns truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u8()?);
        reader.finish()?;
        Ok(value)
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.mode)?;
        Ok(writer.finish())
    }
}
