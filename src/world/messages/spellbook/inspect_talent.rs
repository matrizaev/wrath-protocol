//! Server inspection talent and equipped-gear body.

use std::collections::TryReserveError;

use super::{SpellbookError, TalentInfoSpec};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

const GEAR_SLOT_COUNT: usize = 19;
const GEAR_SLOT_MASK: u32 = 0x0007_FFFF;
const ENCHANTMENT_SLOT_COUNT: usize = 16;

/// One talent group carried by `SMSG_INSPECT_TALENT`.
///
/// Native client and `AzerothCore` place each group's glyph list directly after
/// that group's talent list. This differs from the pinned wowm candidate's
/// separate message-level glyph list.
///
/// This name aliases the byte-identical `SMSG_TALENTS_INFO` group record.
pub type InspectTalentSpec = TalentInfoSpec;

/// One occupied equipment slot in `SMSG_INSPECT_TALENT`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InspectTalentGear {
    item_id: u32,
    enchantments: [Option<u16>; ENCHANTMENT_SLOT_COUNT],
    random_property_id: u16,
    creator: Guid,
    suffix_factor: u32,
}

impl InspectTalentGear {
    /// Constructs gear while retaining each raw enchantment-mask bit.
    pub const fn new(
        item_id: u32,
        enchantments: [Option<u16>; ENCHANTMENT_SLOT_COUNT],
        random_property_id: u16,
        creator: Guid,
        suffix_factor: u32,
    ) -> Self {
        Self {
            item_id,
            enchantments,
            random_property_id,
            creator,
            suffix_factor,
        }
    }

    /// Returns raw item entry.
    #[must_use]
    pub const fn item_id(self) -> u32 {
        self.item_id
    }

    /// Returns the 16 optional enchantment slots in mask-bit order.
    #[must_use]
    pub const fn enchantments(&self) -> &[Option<u16>; ENCHANTMENT_SLOT_COUNT] {
        &self.enchantments
    }

    /// Returns raw 16-bit random-property representation.
    #[must_use]
    pub const fn random_property_id(self) -> u16 {
        self.random_property_id
    }

    /// Returns item creator GUID.
    pub const fn creator(self) -> Guid {
        self.creator
    }

    /// Returns raw item suffix factor.
    #[must_use]
    pub const fn suffix_factor(self) -> u32 {
        self.suffix_factor
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        let item_id = reader.read_u32_le()?;
        let enchantment_mask = reader.read_u16_le()?;
        let enchantment_count = usize::try_from(enchantment_mask.count_ones()).map_err(|_| {
            SpellbookError::LengthOverflow {
                field: "inspect talent enchantment count",
            }
        })?;
        let enchantment_bytes =
            enchantment_count
                .checked_mul(2)
                .ok_or(SpellbookError::LengthOverflow {
                    field: "inspect talent enchantment bytes",
                })?;
        let minimum_tail = 7_usize;
        let required =
            enchantment_bytes
                .checked_add(minimum_tail)
                .ok_or(SpellbookError::LengthOverflow {
                    field: "inspect talent gear minimum size",
                })?;
        reader.require_remaining(required)?;

        let mut enchantments = [None; ENCHANTMENT_SLOT_COUNT];
        let mut remaining_mask = enchantment_mask;
        for enchantment in &mut enchantments {
            if remaining_mask & 1 != 0 {
                *enchantment = Some(reader.read_u16_le()?);
            }
            remaining_mask >>= 1;
        }

        let random_property_id = reader.read_u16_le()?;
        let creator = Guid::read_packed(reader)?;
        let suffix_factor = reader.read_u32_le()?;

        Ok(Self::new(
            item_id,
            enchantments,
            random_property_id,
            creator,
            suffix_factor,
        ))
    }

    fn encoded_body_len(self) -> Result<usize, SpellbookError> {
        let enchantment_count = self
            .enchantments
            .iter()
            .filter(|enchantment| enchantment.is_some())
            .count();
        let enchantment_bytes =
            enchantment_count
                .checked_mul(2)
                .ok_or(SpellbookError::LengthOverflow {
                    field: "inspect talent enchantment bytes",
                })?;
        12_usize
            .checked_add(enchantment_bytes)
            .and_then(|length| length.checked_add(self.creator.encoded_packed_len()))
            .ok_or(SpellbookError::LengthOverflow {
                field: "inspect talent gear body",
            })
    }

    fn write(self, writer: &mut Writer) -> Result<(), SpellbookError> {
        let mut enchantment_mask = 0_u16;
        let mut bit = 1_u16;
        for enchantment in &self.enchantments {
            if enchantment.is_some() {
                enchantment_mask |= bit;
            }
            bit = bit.rotate_left(1);
        }

        writer.write_u32_le(self.item_id)?;
        writer.write_u16_le(enchantment_mask)?;
        for enchantment in self.enchantments.iter().flatten() {
            writer.write_u16_le(*enchantment)?;
        }
        writer.write_u16_le(self.random_property_id)?;
        self.creator.write_packed(writer)?;
        writer.write_u32_le(self.suffix_factor)?;
        Ok(())
    }
}

/// Sparse 19-slot equipment layout from `SMSG_INSPECT_TALENT`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InspectTalentGearSet {
    raw_slot_mask: u32,
    slots: [Option<InspectTalentGear>; GEAR_SLOT_COUNT],
}

impl InspectTalentGearSet {
    /// Constructs a slot set, requiring low 19 mask bits to match slot entries.
    ///
    /// Bits above native slot 18 are retained unchanged; native parser does not
    /// associate those bits with further gear records.
    ///
    /// # Errors
    /// Returns `MaskMismatch` when occupied slots disagree with the low 19 bits.
    pub fn try_new(
        raw_slot_mask: u32,
        slots: [Option<InspectTalentGear>; GEAR_SLOT_COUNT],
    ) -> Result<Self, SpellbookError> {
        let mut slots_mask = 0_u32;
        let mut bit = 1_u32;
        for slot in &slots {
            if slot.is_some() {
                slots_mask |= bit;
            }
            bit = bit.rotate_left(1);
        }

        let selected_slots = raw_slot_mask & GEAR_SLOT_MASK;
        if selected_slots != slots_mask {
            return Err(SpellbookError::MaskMismatch {
                field: "inspect talent gear slots",
                raw_mask: raw_slot_mask,
                expected_mask: slots_mask,
            });
        }

        Ok(Self {
            raw_slot_mask,
            slots,
        })
    }

    /// Returns the full raw mask, including unparsed high bits.
    #[must_use]
    pub const fn raw_slot_mask(&self) -> u32 {
        self.raw_slot_mask
    }

    /// Returns the 19 native equipment slots in bit order.
    #[must_use]
    pub const fn slots(&self) -> &[Option<InspectTalentGear>; GEAR_SLOT_COUNT] {
        &self.slots
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        let raw_slot_mask = reader.read_u32_le()?;
        let selected_count = usize::try_from((raw_slot_mask & GEAR_SLOT_MASK).count_ones())
            .map_err(|_| SpellbookError::LengthOverflow {
                field: "inspect talent gear-slot count",
            })?;
        let minimum_records =
            selected_count
                .checked_mul(13)
                .ok_or(SpellbookError::LengthOverflow {
                    field: "inspect talent gear minimum records",
                })?;
        reader.require_remaining(minimum_records)?;

        let mut slots = [None; GEAR_SLOT_COUNT];
        let mut remaining_mask = raw_slot_mask;
        for slot in &mut slots {
            if remaining_mask & 1 != 0 {
                *slot = Some(InspectTalentGear::read(reader)?);
            }
            remaining_mask >>= 1;
        }

        Self::try_new(raw_slot_mask, slots)
    }

    fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        let mut length = 4_usize;
        for gear in self.slots.iter().flatten() {
            length = length.checked_add(gear.encoded_body_len()?).ok_or(
                SpellbookError::LengthOverflow {
                    field: "inspect talent gear-set body",
                },
            )?;
        }
        Ok(length)
    }

    fn write(&self, writer: &mut Writer) -> Result<(), SpellbookError> {
        writer.write_u32_le(self.raw_slot_mask)?;
        for gear in self.slots.iter().flatten() {
            gear.write(writer)?;
        }
        Ok(())
    }
}

/// Server inspection response (`SMSG_INSPECT_TALENT`, S→C, opcode `0x03F4`).
///
/// Body is packed player GUID, unspent points, group count and active group,
/// per-group talent/glyph lists, then a u32 gear mask and up to 19 gear records.
/// Per-gear enchantment masks are u16; their selected values are u16. The
/// pinned wowm inspection declaration instead uses one message-level glyph
/// list and its gear-mask writer emits u16 despite its reader/native/AC u32.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInspectTalent {
    player: Guid,
    unspent_talent_points: u32,
    active_spec: u8,
    specs: Vec<TalentInfoSpec>,
    gear: InspectTalentGearSet,
}

impl SmsgInspectTalent {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03F4;

    /// Constructs an inspection payload after validating all u8-counted arrays.
    ///
    /// # Errors
    /// Returns count-width, mask-invariant, or checked-size errors.
    pub fn try_new(
        player: Guid,
        unspent_talent_points: u32,
        active_spec: u8,
        specs: Vec<TalentInfoSpec>,
        gear: InspectTalentGearSet,
    ) -> Result<Self, SpellbookError> {
        count_u8(specs.len(), "inspect talent specs")?;
        for spec in &specs {
            spec.encoded_body_len()?;
        }
        let value = Self {
            player,
            unspent_talent_points,
            active_spec,
            specs,
            gear,
        };
        value.encoded_body_len()?;
        Ok(value)
    }

    /// Returns inspected player GUID.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Returns raw unspent talent-point count.
    #[must_use]
    pub const fn unspent_talent_points(&self) -> u32 {
        self.unspent_talent_points
    }

    /// Returns raw active-spec selector.
    #[must_use]
    pub const fn active_spec(&self) -> u8 {
        self.active_spec
    }

    /// Borrows talent groups in wire order.
    #[must_use]
    pub fn specs(&self) -> &[TalentInfoSpec] {
        &self.specs
    }

    /// Borrows gear-mask and equipment slots.
    #[must_use]
    pub const fn gear(&self) -> &InspectTalentGearSet {
        &self.gear
    }

    /// Decodes one complete inspection body.
    ///
    /// Count-driven talent, glyph, gear, and enchantment regions are checked
    /// against remaining bytes before allocation or iteration. Unknown high
    /// gear-mask bits are preserved but select no native slot records.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, allocation, mask, primitive, or
    /// checked-size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        let player = Guid::read_packed(reader)?;
        let unspent_talent_points = reader.read_u32_le()?;
        let spec_count = reader.read_u8()?;
        let active_spec = reader.read_u8()?;

        let spec_count_usize = usize::from(spec_count);
        let spec_minimum = spec_count_usize
            .checked_mul(2)
            .and_then(|length| length.checked_add(4))
            .ok_or(SpellbookError::LengthOverflow {
                field: "inspect talent spec minimum region",
            })?;
        reader.require_remaining(spec_minimum)?;

        let mut specs = Vec::new();
        specs
            .try_reserve_exact(spec_count_usize)
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "inspect talent specs",
                source,
            })?;
        for _ in 0..spec_count {
            specs.push(TalentInfoSpec::read(reader)?);
        }

        let gear = InspectTalentGearSet::read(reader)?;
        Self::try_new(player, unspent_talent_points, active_spec, specs, gear)
    }

    /// Returns checked exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        count_u8(self.specs.len(), "inspect talent specs")?;
        let mut length = self.player.encoded_packed_len().checked_add(6).ok_or(
            SpellbookError::LengthOverflow {
                field: "inspect talent fixed prefix",
            },
        )?;
        for spec in &self.specs {
            length = length.checked_add(spec.encoded_body_len()?).ok_or(
                SpellbookError::LengthOverflow {
                    field: "inspect talent spec array",
                },
            )?;
        }
        length
            .checked_add(self.gear.encoded_body_len()?)
            .ok_or(SpellbookError::LengthOverflow {
                field: "inspect talent body",
            })
    }

    /// Encodes one complete inspection body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, primitive, or writer errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.player.write_packed(&mut writer)?;
        writer.write_u32_le(self.unspent_talent_points)?;
        writer.write_u8(count_u8(self.specs.len(), "inspect talent specs")?)?;
        writer.write_u8(self.active_spec)?;
        for spec in &self.specs {
            spec.write(&mut writer)?;
        }
        self.gear.write(&mut writer)?;
        Ok(writer.finish())
    }
}

fn count_u8(count: usize, field: &'static str) -> Result<u8, SpellbookError> {
    u8::try_from(count).map_err(|_| SpellbookError::CountOverflow {
        field,
        count,
        maximum: usize::from(u8::MAX),
    })
}
