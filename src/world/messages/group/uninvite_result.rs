//! Group-uninvite notification body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server group-uninvite notification (`SMSG_GROUP_UNINVITE`, S→C, opcode
/// `0x0077`).
///
/// The native and wowdecomp handlers remove group state and signal the relevant
/// event without body reads. This codec accepts exactly zero bytes; native EOF
/// and trailing-byte behavior remain untraced.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGroupUninvite;

impl SmsgGroupUninvite {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0077;

    /// Decodes the valid empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error when `input` is not empty.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(value)
    }

    pub(crate) const fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns exact zero-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// Returns an output-allocation error.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
