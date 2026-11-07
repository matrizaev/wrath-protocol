//! Party-squelch request and notification bodies.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client party-silence request (`CMSG_PARTY_SILENCE`, C→S, opcode `0x03DD`).
///
/// Native sender writes a full GUID followed by one raw octet. This codec does
/// not interpret the octet as a boolean or enforce server policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPartySilence {
    /// Target's full GUID.
    pub target: Guid,
    /// Raw trailing octet.
    pub value: u8,
}

impl CmsgPartySilence {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03DD;

    /// Decodes exactly one full GUID and one raw octet.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            target: Guid::read_full(&mut reader)?,
            value: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact nine-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes full GUID then raw octet.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        writer.write_u8(self.value)?;
        Ok(writer.finish())
    }
}

/// Client party-unsilence request (`CMSG_PARTY_UNSILENCE`, C→S, opcode `0x03DE`).
///
/// Native sender writes a full GUID followed by one raw octet. This codec does
/// not interpret the octet as a boolean or enforce server policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPartyUnsilence {
    /// Target's full GUID.
    pub target: Guid,
    /// Raw trailing octet.
    pub value: u8,
}

impl CmsgPartyUnsilence {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03DE;

    /// Decodes exactly one full GUID and one raw octet.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            target: Guid::read_full(&mut reader)?,
            value: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact nine-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes full GUID then raw octet.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        writer.write_u8(self.value)?;
        Ok(writer.finish())
    }
}

/// Native S→C receiver body for `MSG_NOTIFY_PARTY_SQUELCH` (`0x03DF`).
///
/// The client handler reads one raw little-endian `u32`. The C→S candidate is
/// reviewed catalog-only/nonblocking; no C→S body or empty-body claim is made.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgNotifyPartySquelch {
    /// Raw notification word.
    pub value: u32,
}

impl SmsgNotifyPartySquelch {
    /// Opcode.
    pub const OPCODE: u16 = 0x03DF;

    /// Decodes exactly one raw word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        Ok(Self {
            value: reader.read_u32_le()?,
        })
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw word.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.value)?;
        Ok(writer.finish())
    }
}

/// Server party-squelch echo (`SMSG_ECHO_PARTY_SQUELCH`, S→C, opcode `0x03F6`).
///
/// Native receiver reads a full GUID followed by one raw little-endian `u32`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEchoPartySquelch {
    /// Target's full GUID.
    pub target: Guid,
    /// Raw state word.
    pub state: u32,
}

impl SmsgEchoPartySquelch {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03F6;

    /// Decodes exactly one full GUID and one raw word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        Ok(Self {
            target: Guid::read_full(reader)?,
            state: reader.read_u32_le()?,
        })
    }

    /// Returns exact twelve-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        12
    }

    /// Encodes full GUID then raw state word.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        writer.write_u32_le(self.state)?;
        Ok(writer.finish())
    }
}
