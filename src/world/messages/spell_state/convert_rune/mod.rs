//! `SMSG_CONVERT_RUNE` (S→C, opcode `0x0486`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Rune index and new type as raw bytes; no gameplay-range validation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgConvertRune {
    index: u8,
    new_type: u8,
}

impl SmsgConvertRune {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0486;

    /// Constructs rune conversion.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(index: u8, new_type: u8) -> Result<Self, SpellStateError> {
        Ok(Self { index, new_type })
    }

    /// Returns raw rune index.
    #[must_use]
    pub const fn index(self) -> u8 {
        self.index
    }

    /// Returns raw new type.
    #[must_use]
    pub const fn new_type(self) -> u8 {
        self.new_type
    }

    /// Decodes exact two-byte body.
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
        Self::try_new(reader.read_u8()?, reader.read_u8()?)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(2)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.index)?;
        writer.write_u8(self.new_type)?;
        Ok(writer.finish())
    }
}
