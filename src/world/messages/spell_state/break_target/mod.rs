//! `SMSG_BREAK_TARGET` (S→C, opcode `0x0152`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server target-break notification; body contains one packed GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBreakTarget {
    target: Guid,
}

impl SmsgBreakTarget {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0152;

    /// Constructs notification.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(target: Guid) -> Result<Self, SpellStateError> {
        Ok(Self { target })
    }

    /// Returns target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Decodes one complete packed-GUID body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let target = Guid::read_packed(reader)?;
        Self::try_new(target)
    }

    /// Returns canonical encoded body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(self.target.encoded_packed_len())
    }

    /// Encodes canonical packed GUID body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.target.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}
