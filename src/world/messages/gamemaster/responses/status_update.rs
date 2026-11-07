//! `SMSG_GMRESPONSE_STATUS_UPDATE` (S→C, opcode `0x04F1`).

use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::world::messages::gamemaster::GameMasterError;

/// Raw response-status octet; every nonzero value remains distinguishable.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGmResponseStatusUpdate {
    /// Uninterpreted native status byte.
    pub show_survey: u8,
}

impl SmsgGmResponseStatusUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04F1;

    /// Decodes exactly one raw status octet.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameMasterError> {
        Ok(Self {
            show_survey: reader.read_u8()?,
        })
    }

    /// Returns fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes the raw status octet.
    ///
    /// # Errors
    /// Returns allocation or writer failure without exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.show_survey)?;
        Ok(writer.finish())
    }
}
