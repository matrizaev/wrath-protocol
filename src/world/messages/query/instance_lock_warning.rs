//! `SMSG_INSTANCE_LOCK_WARNING_QUERY` (S→C, opcode 0x0147): two LE u32 words and raw u8.

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Instance lock warning: millisecond interval, encounter mask, and raw trailing byte.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInstanceLockWarningQuery {
    /// Raw millisecond interval.
    pub milliseconds: u32,
    /// Raw encounter bitmask.
    pub encounter_mask: u32,
    /// Uninterpreted trailing octet.
    pub unknown: u8,
}

impl SmsgInstanceLockWarningQuery {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0147;

    /// Decodes exactly nine body bytes; native receiver EOF behavior is unknown.
    ///
    /// # Errors
    ///
    /// Rejects truncated bodies and forbidden trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(response)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            milliseconds: reader.read_u32_le()?,
            encounter_mask: reader.read_u32_le()?,
            unknown: reader.read_u8()?,
        })
    }

    /// Returns exact body length, nine bytes.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(9)
    }

    /// Encodes into private output; failure exposes no partial body.
    ///
    /// # Errors
    ///
    /// Returns write error if allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u32_le(self.milliseconds)?;
        writer.write_u32_le(self.encounter_mask)?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}
