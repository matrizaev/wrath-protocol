//! Wire message: `SMSG_TRAINER_LIST` (S→C, opcode `0x01B1`).

use std::collections::TryReserveError;

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const SPELL_WIRE_LEN: usize = 38;
const FIXED_PREFIX_LEN: usize = 16;

/// Input fields for one `SMSG_TRAINER_LIST` trainer-spell record.
///
/// Values retain raw wire representations. Serialization order is spell ID,
/// state, spell cost, talent-point cost, first rank, required level, required
/// skill, required skill value, then three required spell IDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TrainerSpellFields {
    /// Raw spell ID.
    pub spell_id: u32,
    /// Raw trainer spell state octet.
    pub state: u8,
    /// Raw spell cost.
    pub spell_cost: u32,
    /// Raw talent-point cost.
    pub talent_point_cost: u32,
    /// Raw first-rank field.
    pub first_rank: u32,
    /// Required level octet.
    pub required_level: u8,
    /// Raw required skill ID.
    pub required_skill: u32,
    /// Raw required skill value.
    pub required_skill_value: u32,
    /// Three raw required spell IDs.
    pub required_spells: [u32; 3],
}

/// Trainer-spell row in `SMSG_TRAINER_LIST` (S→C, opcode `0x01B1`).
///
/// Each row occupies 38 bytes: u32 spell ID, u8 state, three u32 cost/rank
/// fields, u8 required level, two u32 skill fields, and three u32 required
/// spell IDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TrainerSpell {
    spell_id: u32,
    state: u8,
    spell_cost: u32,
    talent_point_cost: u32,
    first_rank: u32,
    required_level: u8,
    required_skill: u32,
    required_skill_value: u32,
    required_spells: [u32; 3],
}

impl From<TrainerSpellFields> for TrainerSpell {
    fn from(fields: TrainerSpellFields) -> Self {
        Self {
            spell_id: fields.spell_id,
            state: fields.state,
            spell_cost: fields.spell_cost,
            talent_point_cost: fields.talent_point_cost,
            first_rank: fields.first_rank,
            required_level: fields.required_level,
            required_skill: fields.required_skill,
            required_skill_value: fields.required_skill_value,
            required_spells: fields.required_spells,
        }
    }
}

impl TrainerSpell {
    /// Returns raw spell ID.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Returns raw state octet.
    #[must_use]
    pub const fn state(&self) -> u8 {
        self.state
    }

    /// Returns raw spell cost.
    #[must_use]
    pub const fn spell_cost(&self) -> u32 {
        self.spell_cost
    }

    /// Returns raw talent-point cost.
    #[must_use]
    pub const fn talent_point_cost(&self) -> u32 {
        self.talent_point_cost
    }

    /// Returns raw first-rank field.
    #[must_use]
    pub const fn first_rank(&self) -> u32 {
        self.first_rank
    }

    /// Returns required level.
    #[must_use]
    pub const fn required_level(&self) -> u8 {
        self.required_level
    }

    /// Returns raw required skill ID.
    #[must_use]
    pub const fn required_skill(&self) -> u32 {
        self.required_skill
    }

    /// Returns raw required skill value.
    #[must_use]
    pub const fn required_skill_value(&self) -> u32 {
        self.required_skill_value
    }

    /// Returns three raw required spell IDs.
    #[must_use]
    pub const fn required_spells(&self) -> [u32; 3] {
        self.required_spells
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, VendorError> {
        Ok(Self {
            spell_id: reader.read_u32_le()?,
            state: reader.read_u8()?,
            spell_cost: reader.read_u32_le()?,
            talent_point_cost: reader.read_u32_le()?,
            first_rank: reader.read_u32_le()?,
            required_level: reader.read_u8()?,
            required_skill: reader.read_u32_le()?,
            required_skill_value: reader.read_u32_le()?,
            required_spells: [
                reader.read_u32_le()?,
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ],
        })
    }

    fn write(&self, writer: &mut Writer) -> Result<(), VendorError> {
        writer.write_u32_le(self.spell_id)?;
        writer.write_u8(self.state)?;
        writer.write_u32_le(self.spell_cost)?;
        writer.write_u32_le(self.talent_point_cost)?;
        writer.write_u32_le(self.first_rank)?;
        writer.write_u8(self.required_level)?;
        writer.write_u32_le(self.required_skill)?;
        writer.write_u32_le(self.required_skill_value)?;
        for spell_id in self.required_spells {
            writer.write_u32_le(spell_id)?;
        }
        Ok(())
    }
}

/// Trainer list (`SMSG_TRAINER_LIST`, S→C, opcode `0x01B1`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTrainerList {
    guid: Guid,
    trainer_type: u32,
    spells: Vec<TrainerSpell>,
    greeting: WireCString,
}

impl SmsgTrainerList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01B1;

    /// Creates validated list. Spell count must fit native u32 count field.
    ///
    /// # Errors
    /// Returns count or encoded-size overflow errors.
    pub fn try_new(
        guid: Guid,
        trainer_type: u32,
        spells: Vec<TrainerSpell>,
        greeting: WireCString,
    ) -> Result<Self, VendorError> {
        let value = Self {
            guid,
            trainer_type,
            spells,
            greeting,
        };
        value.checked_spell_count()?;
        value.encoded_body_len()?;
        Ok(value)
    }

    /// Returns trainer's full GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw trainer type.
    #[must_use]
    pub const fn trainer_type(&self) -> u32 {
        self.trainer_type
    }

    /// Returns trainer spell rows.
    #[must_use]
    pub fn spells(&self) -> &[TrainerSpell] {
        &self.spells
    }

    /// Returns raw greeting bytes excluding wire NUL terminator.
    #[must_use]
    pub fn greeting(&self) -> &WireCString {
        &self.greeting
    }

    /// Decodes one complete count-delimited trainer list and NUL greeting.
    ///
    /// Each spell row is 38 bytes. Declared count feasibility is checked
    /// against remaining body bytes before allocation or iteration.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, VendorError> {
        let guid = Guid::new(reader.read_u64_le()?);
        let trainer_type = reader.read_u32_le()?;
        let count =
            usize::try_from(reader.read_u32_le()?).map_err(|_| VendorError::LengthOverflow {
                field: "trainer spell count conversion",
            })?;
        let spell_bytes = count
            .checked_mul(SPELL_WIRE_LEN)
            .ok_or(VendorError::LengthOverflow {
                field: "trainer spell records",
            })?;
        let required = spell_bytes
            .checked_add(1)
            .ok_or(VendorError::LengthOverflow {
                field: "trainer list greeting boundary",
            })?;
        reader.require_remaining(required)?;

        let mut spells = Vec::new();
        spells
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| VendorError::Allocation { source })?;
        for _ in 0..count {
            spells.push(TrainerSpell::read(reader)?);
        }

        let greeting_bytes = WireCString::read_terminated_bytes(reader)?;
        let greeting = WireCString::try_from_bytes(greeting_bytes)?;
        Self::try_new(guid, trainer_type, spells, greeting)
    }

    /// Returns exact body length including count and greeting NUL.
    ///
    /// # Errors
    /// Returns count conversion or checked-size overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, VendorError> {
        self.checked_spell_count()?;
        let records =
            self.spells
                .len()
                .checked_mul(SPELL_WIRE_LEN)
                .ok_or(VendorError::LengthOverflow {
                    field: "trainer spell records",
                })?;
        let greeting = self.greeting.encoded_nul_len()?;
        FIXED_PREFIX_LEN
            .checked_add(records)
            .and_then(|length| length.checked_add(greeting))
            .ok_or(VendorError::LengthOverflow {
                field: "trainer list body",
            })
    }

    /// Encodes one complete trainer list body.
    ///
    /// # Errors
    /// Returns size, allocation, or shared writer errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let count = self.checked_spell_count()?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.trainer_type)?;
        writer.write_u32_le(count)?;
        for spell in &self.spells {
            spell.write(&mut writer)?;
        }
        self.greeting.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }

    fn checked_spell_count(&self) -> Result<u32, VendorError> {
        u32::try_from(self.spells.len()).map_err(|_| VendorError::CountTooLargeU32 {
            field: "trainer spells",
            count: self.spells.len(),
            maximum: u32::MAX,
        })
    }
}
