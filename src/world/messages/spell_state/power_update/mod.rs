//! `SMSG_POWER_UPDATE` (S→C, opcode `0x0480`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Lossless power-type byte; identifiers are not closed over game content.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PowerType(u8);

impl PowerType {
    /// Constructs raw power type without catalog validation.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns raw power type byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// Power update for a packed-GUID unit.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPowerUpdate {
    unit: Guid,
    power: PowerType,
    amount: u32,
}

impl SmsgPowerUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0480;

    /// Constructs update preserving unknown power identifiers.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(unit: Guid, power: PowerType, amount: u32) -> Result<Self, SpellStateError> {
        Ok(Self {
            unit,
            power,
            amount,
        })
    }

    /// Returns unit GUID.
    pub const fn unit(self) -> Guid {
        self.unit
    }

    /// Returns power-type value.
    pub const fn power(self) -> PowerType {
        self.power
    }

    /// Returns raw amount word.
    #[must_use]
    pub const fn amount(self) -> u32 {
        self.amount
    }

    /// Decodes packed GUID, power byte and amount word.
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
        let unit = Guid::read_packed(reader)?;
        let power = PowerType::new(reader.read_u8()?);
        let amount = reader.read_u32_le()?;
        Self::try_new(unit, power, amount)
    }

    /// Returns canonical body length.
    /// # Errors
    ///
    /// Returns an error if the encoded length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        self.unit
            .encoded_packed_len()
            .checked_add(5)
            .ok_or(SpellStateError::LengthOverflow {
                field: "power update body",
            })
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        writer.write_u8(self.power.value())?;
        writer.write_u32_le(self.amount)?;
        Ok(writer.finish())
    }
}
