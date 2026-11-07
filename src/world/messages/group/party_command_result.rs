//! Server party-command result body.

use super::GroupError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Server party-command result (`SMSG_PARTY_COMMAND_RESULT`, S→C, opcode
/// `0x007F`). Native receiver reads operation, name, result, then an additional
/// raw result value word omitted by the pinned `wow_messages` declaration.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPartyCommandResult {
    /// Raw operation catalog value.
    pub operation: u32,
    /// Raw NUL-terminated member name, without a UTF-8 assumption.
    pub member: WireCString,
    /// Raw result catalog value.
    pub result: u32,
    /// Additional raw u32 value (used by some LFG result branches).
    pub value: u32,
}

impl SmsgPartyCommandResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x007F;

    /// Decodes exactly one result body: operation, name, result, and value.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, allocation, or
    /// checked-length errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let operation = reader.read_u32_le()?;
        let member = WireCString::try_from_bytes(reader.c_string()?)?;
        let result = reader.read_u32_le()?;
        let value = reader.read_u32_le()?;
        Ok(Self {
            operation,
            member,
            result,
            value,
        })
    }

    /// Returns exact body length, including the member-name terminator.
    ///
    /// # Errors
    /// Returns a checked length-overflow error.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        12_usize
            .checked_add(self.member.encoded_nul_len()?)
            .ok_or(GroupError::Write(WriteError::LengthOverflow {
                field: "party command result body length",
            }))
    }

    /// Encodes the complete result body into a fresh buffer.
    ///
    /// # Errors
    /// Returns checked-size or output-allocation/write failures without
    /// exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_u32_le(self.operation)?;
        writer.write_bytes(self.member.as_bytes())?;
        writer.write_u8(0)?;
        writer.write_u32_le(self.result)?;
        writer.write_u32_le(self.value)?;
        Ok(writer.finish())
    }
}
