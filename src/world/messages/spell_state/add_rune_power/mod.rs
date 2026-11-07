//! `SMSG_ADD_RUNE_POWER` (S→C, opcode `0x0488`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Rune power bitmask word; all unknown and coexisting bits are preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAddRunePower {
    mask: u32,
}

impl SmsgAddRunePower {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0488;

    /// Constructs packet with raw mask.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(mask: u32) -> Result<Self, SpellStateError> {
        Ok(Self { mask })
    }

    /// Returns every mask bit.
    #[must_use]
    pub const fn mask(self) -> u32 {
        self.mask
    }

    /// Decodes exact four-byte body.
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
        Self::try_new(reader.read_u32_le()?)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(4)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.mask)?;
        Ok(writer.finish())
    }
}
