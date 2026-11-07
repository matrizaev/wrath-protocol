//! `SMSG_GM_TICKET_STATUS_UPDATE` (S→C, opcode `0x0328`).

use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::world::messages::gamemaster::GameMasterError;

/// Raw ticket status update; status values do not select additional fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGmTicketStatusUpdate {
    /// Uninterpreted status word.
    pub status: u32,
}

impl SmsgGmTicketStatusUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0328;

    /// Decodes exactly one little-endian status word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameMasterError> {
        Ok(Self {
            status: reader.read_u32_le()?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, GameMasterError> {
        Ok(4)
    }

    /// Encodes the raw status word.
    ///
    /// # Errors
    /// Returns checked allocation or writer failure without exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.status)?;
        Ok(writer.finish())
    }
}
