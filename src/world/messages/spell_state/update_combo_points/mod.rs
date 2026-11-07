//! `SMSG_UPDATE_COMBO_POINTS` (S→C, opcode `0x039D`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Combo-point update: packed target GUID followed by raw point count byte.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUpdateComboPoints {
    target: Guid,
    combo_points: u8,
}

impl SmsgUpdateComboPoints {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x039D;

    /// Constructs update without gameplay-range validation.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(target: Guid, combo_points: u8) -> Result<Self, SpellStateError> {
        Ok(Self {
            target,
            combo_points,
        })
    }

    /// Returns target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Returns raw combo-point byte.
    #[must_use]
    pub const fn combo_points(self) -> u8 {
        self.combo_points
    }

    /// Decodes packed GUID and one point byte.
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
        let combo_points = reader.read_u8()?;
        Self::try_new(target, combo_points)
    }

    /// Returns canonical body length.
    /// # Errors
    ///
    /// Returns an error if the encoded length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        self.target
            .encoded_packed_len()
            .checked_add(1)
            .ok_or(SpellStateError::LengthOverflow {
                field: "combo-point update body",
            })
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.target.write_packed(&mut writer)?;
        writer.write_u8(self.combo_points)?;
        Ok(writer.finish())
    }
}
