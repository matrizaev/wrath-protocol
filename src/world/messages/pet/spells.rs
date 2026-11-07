//! Pet spell/action-bar initialization (`SMSG_PET_SPELLS`, opcode `0x0179`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::Guid;

const ACTION_BAR_SLOTS: usize = 10;
const COOLDOWN_RECORD_LEN: usize = 14;
const ACTIVE_FIXED_LEN: usize = 60;

/// One raw pet cooldown record: spell, category, cooldown, category cooldown.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetSpellCooldown {
    spell_id: u32,
    category: u16,
    cooldown: u32,
    category_cooldown: u32,
}

impl PetSpellCooldown {
    /// Creates a cooldown without interpreting duration or category words.
    pub const fn new(spell_id: u32, category: u16, cooldown: u32, category_cooldown: u32) -> Self {
        Self {
            spell_id,
            category,
            cooldown,
            category_cooldown,
        }
    }

    /// Raw spell identifier.
    #[must_use]
    pub const fn spell_id(&self) -> u32 {
        self.spell_id
    }

    /// Raw category identifier.
    #[must_use]
    pub const fn category(&self) -> u16 {
        self.category
    }

    /// Raw cooldown word.
    #[must_use]
    pub const fn cooldown(&self) -> u32 {
        self.cooldown
    }

    /// Raw category-cooldown word, including sentinel bits.
    #[must_use]
    pub const fn category_cooldown(&self) -> u32 {
        self.category_cooldown
    }

    fn decode(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        Ok(Self {
            spell_id: reader.read_u32_le()?,
            category: reader.read_u16_le()?,
            cooldown: reader.read_u32_le()?,
            category_cooldown: reader.read_u32_le()?,
        })
    }

    fn encode(self, writer: &mut Writer) -> Result<(), PetError> {
        writer.write_u32_le(self.spell_id)?;
        writer.write_u16_le(self.category)?;
        writer.write_u32_le(self.cooldown)?;
        writer.write_u32_le(self.category_cooldown)?;
        Ok(())
    }
}

/// Non-removal fields in a pet action-bar update.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetSpellActionBars {
    family: u16,
    duration: u32,
    react_state: u8,
    command_state: u8,
    flags: u16,
    action_bars: [u32; ACTION_BAR_SLOTS],
    spells: Vec<u32>,
    cooldowns: Vec<PetSpellCooldown>,
}

impl PetSpellActionBars {
    /// Creates action-bar state, preserving raw state and cooldown words.
    ///
    /// # Errors
    /// Returns a typed count error when either counted array exceeds its u8 wire count.
    #[expect(
        clippy::too_many_arguments,
        reason = "active pet wire state has independent fixed words and two counted arrays"
    )]
    pub fn try_new(
        family: u16,
        duration: u32,
        react_state: u8,
        command_state: u8,
        flags: u16,
        action_bars: [u32; ACTION_BAR_SLOTS],
        spells: Vec<u32>,
        cooldowns: Vec<PetSpellCooldown>,
    ) -> Result<Self, PetError> {
        checked_u8_count(spells.len(), "pet spell count")?;
        checked_u8_count(cooldowns.len(), "pet cooldown count")?;
        Ok(Self {
            family,
            duration,
            react_state,
            command_state,
            flags,
            action_bars,
            spells,
            cooldowns,
        })
    }

    /// Raw creature-family word.
    #[must_use]
    pub const fn family(&self) -> u16 {
        self.family
    }

    /// Raw duration word.
    #[must_use]
    pub const fn duration(&self) -> u32 {
        self.duration
    }

    /// Raw reaction-state octet.
    #[must_use]
    pub const fn react_state(&self) -> u8 {
        self.react_state
    }

    /// Raw command-state octet.
    #[must_use]
    pub const fn command_state(&self) -> u8 {
        self.command_state
    }

    /// Raw two-byte state/enable flags, in little-endian wire order.
    #[must_use]
    pub const fn flags(&self) -> u16 {
        self.flags
    }

    /// Ten raw action-bar words.
    #[must_use]
    pub const fn action_bars(&self) -> &[u32; ACTION_BAR_SLOTS] {
        &self.action_bars
    }

    /// Raw spell/action words.
    #[must_use]
    pub fn spells(&self) -> &[u32] {
        &self.spells
    }

    /// Raw cooldown records.
    #[must_use]
    pub fn cooldowns(&self) -> &[PetSpellCooldown] {
        &self.cooldowns
    }
}

/// Pet spell state: zero-GUID removal or a counted active action bar.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetSpells {
    pet: Guid,
    action_bars: Option<PetSpellActionBars>,
}

impl SmsgPetSpells {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0179;

    /// Creates native zero-GUID removal form.
    pub const fn removed() -> Self {
        Self {
            pet: Guid::new(0),
            action_bars: None,
        }
    }

    /// Creates an active action-bar body for a nonzero pet GUID.
    ///
    /// # Errors
    /// Returns an invariant error when `pet` is zero.
    pub fn active(pet: Guid, action_bars: PetSpellActionBars) -> Result<Self, PetError> {
        if pet.value() == 0 {
            return Err(PetError::ZeroPetGuidWithActionBars);
        }
        Ok(Self {
            pet,
            action_bars: Some(action_bars),
        })
    }

    /// Pet GUID. Zero identifies action-bar removal.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Action-bar state, absent only for zero-GUID removal.
    #[must_use]
    pub const fn action_bars(&self) -> Option<&PetSpellActionBars> {
        self.action_bars.as_ref()
    }

    /// Decodes zero-GUID removal or the complete active action-bar body.
    ///
    /// The active form is 60 fixed bytes plus four bytes per spell and
    /// fourteen bytes per cooldown. Both u8 counts are checked against the
    /// remaining input before allocation or iteration. Native uses the GUID,
    /// not packet remainder, to choose the removal branch.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let pet = Guid::new(reader.read_u64_le()?);
        if pet.value() == 0 {
            return Ok(Self::removed());
        }

        let family = reader.read_u16_le()?;
        let duration = reader.read_u32_le()?;
        let react_state = reader.read_u8()?;
        let command_state = reader.read_u8()?;
        let flags = reader.read_u16_le()?;
        let mut action_bars = [0; ACTION_BAR_SLOTS];
        for value in &mut action_bars {
            *value = reader.read_u32_le()?;
        }

        let spell_count = usize::from(reader.read_u8()?);
        let spell_bytes =
            spell_count
                .checked_mul(4)
                .ok_or(PetError::Read(ReadError::LengthOverflow {
                    field: "pet spell array byte length",
                }))?;
        let spell_region =
            spell_bytes
                .checked_add(1)
                .ok_or(PetError::Read(ReadError::LengthOverflow {
                    field: "pet spell array with cooldown count",
                }))?;
        reader.require_remaining(spell_region)?;
        let mut spells = Vec::new();
        spells
            .try_reserve_exact(spell_count)
            .map_err(|source| PetError::Read(ReadError::Allocation { source }))?;
        for _ in 0..spell_count {
            spells.push(reader.read_u32_le()?);
        }

        let cooldown_count = usize::from(reader.read_u8()?);
        let cooldown_bytes =
            cooldown_count
                .checked_mul(COOLDOWN_RECORD_LEN)
                .ok_or(PetError::Read(ReadError::LengthOverflow {
                    field: "pet cooldown array byte length",
                }))?;
        reader.require_remaining(cooldown_bytes)?;
        let mut cooldowns = Vec::new();
        cooldowns
            .try_reserve_exact(cooldown_count)
            .map_err(|source| PetError::Read(ReadError::Allocation { source }))?;
        for _ in 0..cooldown_count {
            cooldowns.push(PetSpellCooldown::decode(reader)?);
        }

        let action_bars = PetSpellActionBars {
            family,
            duration,
            react_state,
            command_state,
            flags,
            action_bars,
            spells,
            cooldowns,
        };
        Ok(Self {
            pet,
            action_bars: Some(action_bars),
        })
    }

    /// Returns the exact complete-body length after checked u8 count arithmetic.
    ///
    /// # Errors
    /// Returns typed count or length-overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, PetError> {
        match &self.action_bars {
            None => Ok(8),
            Some(action_bars) => {
                if self.pet.value() == 0 {
                    return Err(PetError::ZeroPetGuidWithActionBars);
                }
                let spell_count = checked_u8_count(action_bars.spells.len(), "pet spell count")?;
                let cooldown_count =
                    checked_u8_count(action_bars.cooldowns.len(), "pet cooldown count")?;
                let spell_bytes =
                    action_bars
                        .spells
                        .len()
                        .checked_mul(4)
                        .ok_or(PetError::Write(WriteError::LengthOverflow {
                            field: "pet spell array byte length",
                        }))?;
                let cooldown_bytes = action_bars
                    .cooldowns
                    .len()
                    .checked_mul(COOLDOWN_RECORD_LEN)
                    .ok_or(PetError::Write(WriteError::LengthOverflow {
                        field: "pet cooldown array byte length",
                    }))?;
                let _ = (spell_count, cooldown_count);
                ACTIVE_FIXED_LEN
                    .checked_add(spell_bytes)
                    .and_then(|length| length.checked_add(cooldown_bytes))
                    .ok_or(PetError::Write(WriteError::LengthOverflow {
                        field: "pet spells body length",
                    }))
            }
        }
    }

    /// Encodes the selected removal or active body without partial output escape.
    ///
    /// # Errors
    /// Returns typed count, size, or output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.pet.value())?;
        if let Some(action_bars) = &self.action_bars {
            writer.write_u16_le(action_bars.family)?;
            writer.write_u32_le(action_bars.duration)?;
            writer.write_u8(action_bars.react_state)?;
            writer.write_u8(action_bars.command_state)?;
            writer.write_u16_le(action_bars.flags)?;
            for value in &action_bars.action_bars {
                writer.write_u32_le(*value)?;
            }
            writer.write_u8(checked_u8_count(
                action_bars.spells.len(),
                "pet spell count",
            )?)?;
            for spell in &action_bars.spells {
                writer.write_u32_le(*spell)?;
            }
            writer.write_u8(checked_u8_count(
                action_bars.cooldowns.len(),
                "pet cooldown count",
            )?)?;
            for cooldown in &action_bars.cooldowns {
                cooldown.encode(&mut writer)?;
            }
        }
        Ok(writer.finish())
    }
}

fn checked_u8_count(count: usize, field: &'static str) -> Result<u8, PetError> {
    u8::try_from(count).map_err(|_| PetError::Write(WriteError::LengthOverflow { field }))
}
