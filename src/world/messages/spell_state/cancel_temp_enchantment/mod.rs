//! `CMSG_CANCEL_TEMP_ENCHANTMENT` (C→S, opcode `0x0379`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request carrying raw equipment-slot word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCancelTempEnchantment {
    slot: u32,
}

impl CmsgCancelTempEnchantment {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0379;

    /// Constructs request without equipment-policy validation.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(slot: u32) -> Result<Self, SpellStateError> {
        Ok(Self { slot })
    }

    /// Returns raw slot word.
    #[must_use]
    pub const fn slot(self) -> u32 {
        self.slot
    }

    /// Decodes exact four-byte body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let slot = reader.read_u32_le()?;
        reader.finish()?;
        Self::try_new(slot)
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
        writer.write_u32_le(self.slot)?;
        Ok(writer.finish())
    }
}
