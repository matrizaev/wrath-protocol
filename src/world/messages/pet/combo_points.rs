//! Wire message: `SMSG_PET_UPDATE_COMBO_POINTS` (S→C, opcode `0x0492`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server update containing packed unit/target GUIDs and combo-point octet (`0x0492`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetUpdateComboPoints {
    unit: Guid,
    target: Guid,
    combo_points: u8,
}

impl SmsgPetUpdateComboPoints {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0492;

    /// Creates an update preserving both complete semantic GUIDs and raw points.
    pub const fn new(unit: Guid, target: Guid, combo_points: u8) -> Self {
        Self {
            unit,
            target,
            combo_points,
        }
    }

    /// Returns unit GUID.
    pub const fn unit(&self) -> Guid {
        self.unit
    }

    /// Returns target GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Returns raw combo-point octet.
    #[must_use]
    pub const fn combo_points(&self) -> u8 {
        self.combo_points
    }

    /// Decodes two mask-prefixed packed GUIDs and one raw point octet.
    ///
    /// Each packed GUID occupies one to nine bytes. Noncanonical selected zero
    /// octets are accepted by the shared GUID primitive; re-encoding emits its
    /// canonical representation.
    ///
    /// # Errors
    /// Returns typed truncation, malformed packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let unit = Guid::read_packed(reader)?;
        let target = Guid::read_packed(reader)?;
        let combo_points = reader.read_u8()?;
        Ok(Self {
            unit,
            target,
            combo_points,
        })
    }

    /// Returns exact canonical body length.
    ///
    /// # Errors
    /// Returns a checked length-overflow error if component lengths cannot be added.
    pub fn encoded_body_len(&self) -> Result<usize, PetError> {
        self.unit
            .encoded_packed_len()
            .checked_add(self.target.encoded_packed_len())
            .and_then(|length| length.checked_add(1))
            .ok_or_else(|| {
                crate::codec::WriteError::LengthOverflow {
                    field: "pet combo-point body length",
                }
                .into()
            })
    }

    /// Encodes canonical packed GUIDs followed by the raw point octet.
    ///
    /// # Errors
    /// Returns typed GUID, length, or allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        self.target.write_packed(&mut writer)?;
        writer.write_u8(self.combo_points)?;
        Ok(writer.finish())
    }
}
