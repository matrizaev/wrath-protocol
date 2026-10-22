//! Corpse-not-in-instance error notification body.

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server corpse-not-in-instance notification (`SMSG_CORPSE_NOT_IN_INSTANCE`,
/// S→C, opcode `0x0506`).
///
/// The native and wowdecomp handlers display the fixed error without reading
/// body fields. This codec accepts exactly zero bytes; native EOF and
/// trailing-byte behavior remain untraced.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCorpseNotInInstance;

impl SmsgCorpseNotInInstance {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0506;

    /// Decodes the valid empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error when `input` is not empty.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        Reader::new(input).finish()?;
        Ok(Self)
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
    pub fn encode_body(self) -> Result<Vec<u8>, DeathError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
