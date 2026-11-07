//! Packed-GUID level-grant message bodies.

use super::ReferralError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Wire message: `CMSG_GRANT_LEVEL` (C→S, opcode `0x040D`).
///
/// Body contains one canonical packed player GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGrantLevel {
    /// Player GUID receiving requested level grant.
    pub player: Guid,
}

impl CmsgGrantLevel {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x040D;

    /// Decodes exactly one packed player GUID.
    ///
    /// Selected zero octets are accepted by the shared GUID reader; encoding
    /// canonicalizes by omitting them.
    ///
    /// # Errors
    /// Returns typed truncation, packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ReferralError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ReferralError> {
        Ok(Self {
            player: Guid::read_packed(reader)?,
        })
    }

    /// Returns the canonical packed-GUID body length.
    ///
    /// # Errors
    /// This bounded packed-GUID length calculation has no failure case.
    pub fn encoded_body_len(&self) -> Result<usize, ReferralError> {
        Ok(self.player.encoded_packed_len())
    }

    /// Encodes the player GUID in canonical packed form.
    ///
    /// # Errors
    /// Returns allocation or writer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ReferralError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.player.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Wire message: `SMSG_PROPOSE_LEVEL_GRANT` (S→C, opcode `0x041F`).
///
/// Body contains one canonical packed player GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgProposeLevelGrant {
    /// Player GUID proposed for a level grant.
    pub player: Guid,
}

impl SmsgProposeLevelGrant {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x041F;

    /// Decodes exactly one packed player GUID.
    ///
    /// Selected zero octets are accepted by the shared GUID reader; encoding
    /// canonicalizes by omitting them.
    ///
    /// # Errors
    /// Returns typed truncation, packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ReferralError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ReferralError> {
        Ok(Self {
            player: Guid::read_packed(reader)?,
        })
    }

    /// Returns the canonical packed-GUID body length.
    ///
    /// # Errors
    /// This bounded packed-GUID length calculation has no failure case.
    pub fn encoded_body_len(&self) -> Result<usize, ReferralError> {
        Ok(self.player.encoded_packed_len())
    }

    /// Encodes the player GUID in canonical packed form.
    ///
    /// # Errors
    /// Returns allocation or writer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ReferralError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.player.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Wire message: `CMSG_ACCEPT_LEVEL_GRANT` (C→S, opcode `0x0420`).
///
/// Body contains one canonical packed grantor GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAcceptLevelGrant {
    /// GUID of the player whose grant is being accepted.
    pub guid: Guid,
}

impl CmsgAcceptLevelGrant {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0420;

    /// Decodes exactly one packed GUID.
    ///
    /// Selected zero octets are accepted by the shared GUID reader; encoding
    /// canonicalizes by omitting them.
    ///
    /// # Errors
    /// Returns typed truncation, packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ReferralError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ReferralError> {
        Ok(Self {
            guid: Guid::read_packed(reader)?,
        })
    }

    /// Returns the canonical packed-GUID body length.
    ///
    /// # Errors
    /// This bounded packed-GUID length calculation has no failure case.
    pub fn encoded_body_len(&self) -> Result<usize, ReferralError> {
        Ok(self.guid.encoded_packed_len())
    }

    /// Encodes the GUID in canonical packed form.
    ///
    /// # Errors
    /// Returns allocation or writer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ReferralError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
