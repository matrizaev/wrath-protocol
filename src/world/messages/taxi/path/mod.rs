//! Taxi activation request bodies: `CMSG_ACTIVATETAXI` C→S `0x01AD` and
//! `CMSG_ACTIVATETAXIEXPRESS` C→S `0x0312`.

use super::TaxiError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Ordered taxi node IDs; no route, fare or node-membership validation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[must_use]
pub struct TaxiPath {
    nodes: Vec<u32>,
    count: u32,
    body_len: usize,
}

impl TaxiPath {
    /// Validates the u32 count and complete express-body size before retaining nodes.
    ///
    /// # Errors
    /// Returns `PathLength` if count or size arithmetic cannot be represented.
    pub fn try_new(nodes: Vec<u32>) -> Result<Self, TaxiError> {
        let length_error = || TaxiError::PathLength { count: nodes.len() };
        let count = u32::try_from(nodes.len()).map_err(|_| length_error())?;
        let body_len = nodes
            .len()
            .checked_mul(4)
            .and_then(|n| n.checked_add(12))
            .ok_or_else(length_error)?;
        Ok(Self {
            nodes,
            count,
            body_len,
        })
    }

    /// Ordered raw node IDs, including zero and unknown IDs.
    #[must_use]
    pub fn nodes(&self) -> &[u32] {
        &self.nodes
    }
}

/// `CMSG_ACTIVATETAXIEXPRESS` (C→S, 0x0312): full GUID, u32 count, node words.
/// Body length is 12 + 4N; unlike older builds there is no total-cost word.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[must_use]
pub struct CmsgActivatetaxiexpress {
    guid: Guid,
    path: TaxiPath,
}

impl CmsgActivatetaxiexpress {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0312;

    /// Retains a validated path; zero nodes is representable.
    pub const fn new(guid: Guid, path: TaxiPath) -> Self {
        Self { guid, path }
    }

    /// Source NPC GUID, encoded in full.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Ordered path; eligibility belongs to caller.
    #[must_use]
    pub const fn path(&self) -> &TaxiPath {
        &self.path
    }

    /// Exact body size, excluding opcode/header.
    ///
    /// # Errors
    /// Infallible for a constructed value.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(self.path.body_len)
    }

    /// Decodes the complete body. Checks count feasibility before allocation/looping.
    ///
    /// # Errors
    /// Returns typed truncation, impossible count, allocation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_full(&mut reader)?;
        let count = reader.read_u32_le()?;
        let remaining = reader.remaining()?;
        let length = usize::try_from(count)
            .ok()
            .and_then(|n| n.checked_mul(4))
            .filter(|n| *n <= remaining)
            .ok_or(TaxiError::NodeCount { count, remaining })?;
        let mut nodes = Vec::new();
        nodes
            .try_reserve_exact(length / 4)
            .map_err(|source| TaxiError::Allocation { source })?;
        for _ in 0..count {
            nodes.push(reader.read_u32_le()?);
        }
        reader.finish()?;
        Ok(Self::new(guid, TaxiPath::try_new(nodes)?))
    }

    /// Encodes a fresh complete body; failures expose no partial bytes.
    ///
    /// # Errors
    /// Returns checked output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(self.path.body_len)?;
        writer.write_bytes(&self.guid.to_full_bytes())?;
        writer.write_u32_le(self.path.count)?;
        for node in &self.path.nodes {
            writer.write_u32_le(*node)?;
        }
        Ok(writer.finish())
    }
}

/// `CMSG_ACTIVATETAXI` (C→S, 0x01AD): full GUID, source and destination u32.
/// Exactly 16 bytes; not a counted express path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct TaxiActivation {
    guid: Guid,
    source_node: u32,
    destination_node: u32,
}

impl TaxiActivation {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01AD;
    /// Constructs raw protocol IDs without route/permission policy.
    pub const fn new(guid: Guid, source_node: u32, destination_node: u32) -> Self {
        Self {
            guid,
            source_node,
            destination_node,
        }
    }
    /// Source NPC GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Source node ID.
    #[must_use]
    pub const fn source_node(&self) -> u32 {
        self.source_node
    }
    /// Destination node ID.
    #[must_use]
    pub const fn destination_node(&self) -> u32 {
        self.destination_node
    }
    /// Exact body length.
    ///
    /// # Errors
    /// Infallible for this fixed representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(16)
    }
    /// Decodes exactly 16 bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::new(
            Guid::read_full(&mut reader)?,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
        );
        reader.finish()?;
        Ok(value)
    }
    /// Encodes a complete body without exposing partial output on error.
    ///
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_bytes(&self.guid.to_full_bytes())?;
        writer.write_u32_le(self.source_node)?;
        writer.write_u32_le(self.destination_node)?;
        Ok(writer.finish())
    }
}
