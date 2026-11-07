//! Instance-ownership notification body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification of raid-instance ownership (`SMSG_UPDATE_INSTANCE_OWNERSHIP`,
/// S→C, opcode `0x032B`). The native client reads a raw word; keep all values,
/// including noncanonical boolean representations, rather than reducing to `bool`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUpdateInstanceOwnership {
    /// Raw saved-to-raid state word.
    pub player_is_saved_to_a_raid: u32,
}

impl SmsgUpdateInstanceOwnership {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x032B;

    /// Decodes exactly one raw little-endian word.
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
            player_is_saved_to_a_raid: reader.read_u32_le()?,
        })
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the raw state word.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.player_is_saved_to_a_raid)?;
        Ok(writer.finish())
    }
}
