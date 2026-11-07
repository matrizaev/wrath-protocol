//! Wire message `SMSG_CLEAR_TARGET` (S→C, opcode `0x03BF`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server target-clear notification (`SMSG_CLEAR_TARGET`, S→C, opcode `0x03BF`).
///
/// Body is exactly one full, little-endian u64 GUID; it is not packed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgClearTarget {
    target: Guid,
}

impl SmsgClearTarget {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03BF;

    /// Constructs a target-clear body.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(target: Guid) -> Result<Self, SpellStateError> {
        Ok(Self { target })
    }

    /// Returns the full target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Decodes exactly eight body bytes and rejects trailing data.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        Self::try_new(Guid::read_full(reader)?)
    }

    /// Returns the fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(8)
    }

    /// Encodes the full GUID without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
