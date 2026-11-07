//! Trainer purchase request/success/failure bodies for opcodes `0x01B2`–`0x01B4`.

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Trainer spell purchase (`CMSG_TRAINER_BUY_SPELL`, C→S, opcode `0x01B2`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTrainerBuySpell {
    guid: Guid,
    spell_id: u32,
}

impl CmsgTrainerBuySpell {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01B2;

    /// Creates purchase request from full trainer GUID and raw spell ID.
    pub const fn new(guid: Guid, spell_id: u32) -> Self {
        Self { guid, spell_id }
    }

    /// Returns trainer's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw spell ID.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::new(reader.read_u64_le()?), reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(12)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(12)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.spell_id)?;
        Ok(writer.finish())
    }
}

/// Trainer purchase success (`SMSG_TRAINER_BUY_SUCCEEDED`, S→C, opcode `0x01B3`).
///
/// Pinned `AzerothCore` writer and `wow_messages` codec agree on full trainer GUID
/// followed by raw spell ID. Build-12340 client has no registered receiver;
/// codec models server-to-client wire representation, not client behavior.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTrainerBuySucceeded {
    guid: Guid,
    spell_id: u32,
}

impl SmsgTrainerBuySucceeded {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01B3;

    /// Creates success response from full trainer GUID and raw spell ID.
    pub const fn new(guid: Guid, spell_id: u32) -> Self {
        Self { guid, spell_id }
    }

    /// Returns trainer's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw spell ID.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Decodes one complete 12-byte body.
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
        Ok(Self::new(
            Guid::new(reader.read_u64_le()?),
            reader.read_u32_le()?,
        ))
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(12)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(12)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.spell_id)?;
        Ok(writer.finish())
    }
}

/// Trainer purchase failure (`SMSG_TRAINER_BUY_FAILED`, S→C, opcode `0x01B4`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTrainerBuyFailed {
    guid: Guid,
    spell_id: u32,
    reason: u32,
}

impl SmsgTrainerBuyFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01B4;

    /// Creates failure response, preserving raw reason value.
    pub const fn new(guid: Guid, spell_id: u32, reason: u32) -> Self {
        Self {
            guid,
            spell_id,
            reason,
        }
    }

    /// Returns trainer's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw spell ID.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Returns raw result/reason word.
    #[must_use]
    pub const fn reason(&self) -> u32 {
        self.reason
    }

    /// Decodes one complete 16-byte body.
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
        Ok(Self::new(
            Guid::new(reader.read_u64_le()?),
            reader.read_u32_le()?,
            reader.read_u32_le()?,
        ))
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail; always returns `Ok(16)`.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(16)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.spell_id)?;
        writer.write_u32_le(self.reason)?;
        Ok(writer.finish())
    }
}
