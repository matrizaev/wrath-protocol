//! Bank item-transfer requests, opcodes `0x0282` and `0x0283`.

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Move item to or from bank (`CMSG_AUTOSTORE_BANK_ITEM`, C→S, opcode `0x0282`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAutostoreBankItem {
    bag: u8,
    slot: u8,
}

impl CmsgAutostoreBankItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0282;

    /// Creates request preserving raw bag and slot octets.
    pub const fn new(bag: u8, slot: u8) -> Self {
        Self { bag, slot }
    }

    /// Returns raw bag octet.
    #[must_use]
    pub const fn bag(&self) -> u8 {
        self.bag
    }

    /// Returns raw slot octet.
    #[must_use]
    pub const fn slot(&self) -> u8 {
        self.slot
    }

    /// Decodes one complete two-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u8()?, reader.read_u8()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(2)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(2)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(2)?;
        writer.write_u8(self.bag)?;
        writer.write_u8(self.slot)?;
        Ok(writer.finish())
    }
}

/// Move item into bank (`CMSG_AUTOBANK_ITEM`, C→S, opcode `0x0283`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAutobankItem {
    bag: u8,
    slot: u8,
}

impl CmsgAutobankItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0283;

    /// Creates request preserving raw bag and slot octets.
    pub const fn new(bag: u8, slot: u8) -> Self {
        Self { bag, slot }
    }

    /// Returns raw bag octet.
    #[must_use]
    pub const fn bag(&self) -> u8 {
        self.bag
    }

    /// Returns raw slot octet.
    #[must_use]
    pub const fn slot(&self) -> u8 {
        self.slot
    }

    /// Decodes one complete two-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u8()?, reader.read_u8()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(2)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(2)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(2)?;
        writer.write_u8(self.bag)?;
        writer.write_u8(self.slot)?;
        Ok(writer.finish())
    }
}
