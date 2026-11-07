//! `SMSG_PLAYER_SKINNED` (S→C, opcode `0x02BC`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Player-skinned notification; spirit-released field stays raw u8.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayerSkinned {
    spirit_released: u8,
}

impl SmsgPlayerSkinned {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02BC;

    /// Constructs packet without boolean normalization.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(spirit_released: u8) -> Result<Self, SpellStateError> {
        Ok(Self { spirit_released })
    }

    /// Returns raw spirit-released byte.
    #[must_use]
    pub const fn spirit_released(self) -> u8 {
        self.spirit_released
    }

    /// Decodes exact one-byte body.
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
        Self::try_new(reader.read_u8()?)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(1)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.spirit_released)?;
        Ok(writer.finish())
    }
}
