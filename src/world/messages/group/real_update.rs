//! Real-party or raid roster summary.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server real-group summary (`SMSG_REAL_GROUP_UPDATE`, S→C, opcode `0x0397`).
/// Body contains raw flags, member count, and full leader GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRealGroupUpdate {
    /// Raw group flags; unknown and combined bits are preserved.
    pub flags: u8,
    /// Raw member count.
    pub count: u32,
    /// Full eight-byte leader GUID.
    pub leader: Guid,
}

impl SmsgRealGroupUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0397;

    /// Decodes exactly one flags byte, one u32 count, and one full GUID.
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
            flags: reader.read_u8()?,
            count: reader.read_u32_le()?,
            leader: Guid::read_full(reader)?,
        })
    }

    /// Returns exact thirteen-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        13
    }

    /// Encodes raw flags, count, and full little-endian GUID.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.flags)?;
        writer.write_u32_le(self.count)?;
        writer.write_u64_le(self.leader.value())?;
        Ok(writer.finish())
    }
}
