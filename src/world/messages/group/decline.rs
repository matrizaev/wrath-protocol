//! Group-decline request and notification bodies.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client group-decline request (`CMSG_GROUP_DECLINE`, C→S, opcode `0x0073`).
///
/// Native sender writes opcode only. Body is exactly empty.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupDecline;

impl CmsgGroupDecline {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0073;

    /// Decodes the empty request body and rejects any supplied bytes.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty request body.
    ///
    /// # Errors
    /// Returns an output-allocation error.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}

/// Server group-decline notification (`SMSG_GROUP_DECLINE`, S→C, opcode `0x0074`).
///
/// Body is one raw NUL-terminated name. Native client reads into a 48-byte
/// local buffer; that storage capacity is not treated as a general wire cap.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGroupDecline {
    /// Raw name bytes, excluding wire terminator; no UTF-8 assumption.
    pub name: WireCString,
}

impl SmsgGroupDecline {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0074;

    /// Decodes one complete NUL-terminated name body.
    ///
    /// # Errors
    /// Returns a string primitive error for missing terminators, trailing bytes,
    /// or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let name_bytes = WireCString::read_terminated_bytes(reader)?;
        Ok(Self {
            name: WireCString::try_from_bytes(name_bytes)?,
        })
    }

    /// Returns checked body length including the NUL terminator.
    ///
    /// # Errors
    /// Returns a length-overflow error if the terminator cannot be counted.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Ok(self.name.encoded_nul_len()?)
    }

    /// Encodes raw name bytes and one NUL terminator into a fresh buffer.
    ///
    /// # Errors
    /// Returns checked length, reservation, or write errors without exposing a
    /// partial output buffer.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_bytes(self.name.as_bytes())?;
        writer.write_u8(0)?;
        Ok(writer.finish())
    }
}
