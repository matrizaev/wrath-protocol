//! Personal-bank request and response bodies, opcodes `0x01B7`–`0x01BA`.

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Bank activation (`CMSG_BANKER_ACTIVATE`, C→S, opcode `0x01B7`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBankerActivate {
    guid: Guid,
}

impl CmsgBankerActivate {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01B7;

    /// Creates activation request with banker's full GUID.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }

    /// Returns banker's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::new(reader.read_u64_le()?));
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(8)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Bank display response (`SMSG_SHOW_BANK`, S→C, opcode `0x01B8`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgShowBank {
    guid: Guid,
}

impl SmsgShowBank {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01B8;

    /// Creates response with banker's full GUID.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }

    /// Returns banker's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, VendorError> {
        Ok(Self::new(Guid::new(reader.read_u64_le()?)))
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(8)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Bank-slot purchase request (`CMSG_BUY_BANK_SLOT`, C→S, opcode `0x01B9`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBuyBankSlot {
    guid: Guid,
}

impl CmsgBuyBankSlot {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01B9;

    /// Creates purchase request with banker's full GUID.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }

    /// Returns banker's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::new(reader.read_u64_le()?));
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(8)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Bank-slot purchase result (`SMSG_BUY_BANK_SLOT_RESULT`, S→C, opcode `0x01BA`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBuyBankSlotResult {
    result: u32,
}

impl SmsgBuyBankSlotResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01BA;

    /// Creates response preserving raw result word, including unknown values.
    pub const fn new(result: u32) -> Self {
        Self { result }
    }

    /// Returns raw result word.
    #[must_use]
    pub const fn result(&self) -> u32 {
        self.result
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, VendorError> {
        Ok(Self::new(reader.read_u32_le()?))
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(4)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(4)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.result)?;
        Ok(writer.finish())
    }
}
