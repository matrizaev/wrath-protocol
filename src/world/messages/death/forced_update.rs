//! Wire message: `SMSG_FORCED_DEATH_UPDATE` (S→C, opcode `0x037A`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Forced-death update (`SMSG_FORCED_DEATH_UPDATE`, S→C); body is empty.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgForcedDeathUpdate;

impl SmsgForcedDeathUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x037A;

    /// Constructs the empty update.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes an empty complete body.
    ///
    /// The native handler reads no body fields; this codec does not claim
    /// native unread-suffix behavior and rejects all trailing bytes.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self::new()
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This empty body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, DeathError> {
        Ok(0)
    }

    /// Encodes an empty body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}
