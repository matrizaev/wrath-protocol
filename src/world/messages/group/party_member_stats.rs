//! Mask-selected party-member status bodies (`0x007E` and `0x02F2`).

use std::collections::TryReserveError;

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::{Guid, WireCString};

const STATUS: u32 = 0x0000_0001;
const CUR_HP: u32 = 0x0000_0002;
const MAX_HP: u32 = 0x0000_0004;
const POWER_TYPE: u32 = 0x0000_0008;
const CUR_POWER: u32 = 0x0000_0010;
const MAX_POWER: u32 = 0x0000_0020;
const LEVEL: u32 = 0x0000_0040;
const ZONE: u32 = 0x0000_0080;
const POSITION: u32 = 0x0000_0100;
const AURAS: u32 = 0x0000_0200;
const PET_GUID: u32 = 0x0000_0400;
const PET_NAME: u32 = 0x0000_0800;
const PET_MODEL_ID: u32 = 0x0000_1000;
const PET_CUR_HP: u32 = 0x0000_2000;
const PET_MAX_HP: u32 = 0x0000_4000;
const PET_POWER_TYPE: u32 = 0x0000_8000;
const PET_CUR_POWER: u32 = 0x0001_0000;
const PET_MAX_POWER: u32 = 0x0002_0000;
const PET_AURAS: u32 = 0x0004_0000;
const VEHICLE_SEAT: u32 = 0x0008_0000;
const AURA_ENTRY_LEN: usize = 5;

/// One raw aura spell ID and its trailing flags byte.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PartyAura {
    /// Raw spell identifier.
    pub spell_id: u32,
    /// Raw per-aura flag byte.
    pub flags: u8,
}

/// A 64-bit presence mask and one record for each selected bit.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PartyAuraSet {
    mask: u64,
    entries: Vec<PartyAura>,
}

impl PartyAuraSet {
    /// Constructs an aura block after matching record count to mask population.
    ///
    /// # Errors
    /// Returns a count mismatch or allocation-independent wire validation error.
    pub fn try_new(mask: u64, entries: Vec<PartyAura>) -> Result<Self, GroupError> {
        let expected =
            usize::try_from(mask.count_ones()).map_err(|_| ReadError::LengthOverflow {
                field: "party aura selected-bit count",
            })?;
        if entries.len() != expected {
            return Err(GroupError::AuraCountMismatch {
                actual: entries.len(),
                expected,
            });
        }
        Ok(Self { mask, entries })
    }

    /// Returns raw 64-bit aura presence mask.
    #[must_use]
    pub const fn mask(&self) -> u64 {
        self.mask
    }

    /// Borrows aura records in set-bit order, least-significant bit first.
    #[must_use]
    pub fn entries(&self) -> &[PartyAura] {
        &self.entries
    }

    fn encoded_len(&self) -> Result<usize, GroupError> {
        let entries_len =
            self.entries
                .len()
                .checked_mul(AURA_ENTRY_LEN)
                .ok_or(WriteError::LengthOverflow {
                    field: "party aura record bytes",
                })?;
        entries_len
            .checked_add(8)
            .ok_or(WriteError::LengthOverflow {
                field: "party aura block bytes",
            })
            .map_err(GroupError::from)
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let mask = reader.read_u64_le()?;
        let count = usize::try_from(mask.count_ones()).map_err(|_| ReadError::LengthOverflow {
            field: "party aura selected-bit count",
        })?;
        let entry_bytes = count
            .checked_mul(AURA_ENTRY_LEN)
            .ok_or(ReadError::LengthOverflow {
                field: "party aura entry bytes",
            })?;
        reader.require_remaining(entry_bytes)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ReadError::Allocation { source })?;
        for _ in 0..count {
            entries.push(PartyAura {
                spell_id: reader.read_u32_le()?,
                flags: reader.read_u8()?,
            });
        }
        Self::try_new(mask, entries)
    }

    fn write(&self, writer: &mut Writer) -> Result<(), GroupError> {
        writer.write_u64_le(self.mask)?;
        for entry in &self.entries {
            writer.write_u32_le(entry.spell_id)?;
            writer.write_u8(entry.flags)?;
        }
        Ok(())
    }
}

/// Values selected by the raw party-member update mask.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PartyMemberStatsFields {
    /// Raw two-byte online/status flags.
    pub status: Option<u16>,
    /// Current health (`u32`).
    pub current_health: Option<u32>,
    /// Maximum health (`u32`).
    pub maximum_health: Option<u32>,
    /// Raw power-type byte.
    pub power_type: Option<u8>,
    /// Current power (`u16`).
    pub current_power: Option<u16>,
    /// Maximum power (`u16`).
    pub maximum_power: Option<u16>,
    /// Level (`u16`).
    pub level: Option<u16>,
    /// Zone/map-area identifier (`u16`).
    pub zone: Option<u16>,
    /// Two raw position coordinates (`u16`, `u16`).
    pub position: Option<(u16, u16)>,
    /// Player aura block.
    pub auras: Option<PartyAuraSet>,
    /// Full pet GUID.
    pub pet_guid: Option<Guid>,
    /// Raw NUL-terminated pet name.
    pub pet_name: Option<WireCString>,
    /// Pet model/display identifier (`u16`).
    pub pet_model_id: Option<u16>,
    /// Pet current health (`u32`).
    pub pet_current_health: Option<u32>,
    /// Pet maximum health (`u32`).
    pub pet_maximum_health: Option<u32>,
    /// Raw pet power-type byte.
    pub pet_power_type: Option<u8>,
    /// Pet current power (`u16`).
    pub pet_current_power: Option<u16>,
    /// Pet maximum power (`u16`).
    pub pet_maximum_power: Option<u16>,
    /// Pet aura block.
    pub pet_auras: Option<PartyAuraSet>,
    /// Raw vehicle-seat word (`u32`).
    pub vehicle_seat: Option<u32>,
}

/// Shared decoded payload before the full-response leading byte.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PartyMemberStats {
    guid: Guid,
    mask: u32,
    fields: PartyMemberStatsFields,
}

impl PartyMemberStats {
    /// Constructs a payload after validating that selected known fields exist.
    /// Unknown mask bits are preserved and have no native field reads.
    ///
    /// # Errors
    /// Returns a typed field-mask mismatch or checked-size error.
    pub fn try_new(
        guid: Guid,
        mask: u32,
        fields: PartyMemberStatsFields,
    ) -> Result<Self, GroupError> {
        validate_fields(mask, &fields)?;
        Ok(Self { guid, mask, fields })
    }

    /// Returns decoded packed player GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw update-mask word, including unknown bits.
    #[must_use]
    pub const fn mask(&self) -> u32 {
        self.mask
    }

    /// Borrows the fields selected by `mask`.
    #[must_use]
    pub const fn fields(&self) -> &PartyMemberStatsFields {
        &self.fields
    }

    fn decode(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let guid = Guid::read_packed(reader)?;
        let mask = reader.read_u32_le()?;
        let fields = read_fields(reader, mask)?;
        Self::try_new(guid, mask, fields)
    }

    fn encoded_len(&self) -> Result<usize, GroupError> {
        let mut length = self.guid.encoded_packed_len();
        length = checked_size_add(length, 4, "party stats mask")?;
        length = add_optional_size(
            length,
            self.fields.status.is_some(),
            2,
            "party stats status",
        )?;
        length = add_optional_size(
            length,
            self.fields.current_health.is_some(),
            4,
            "party current health",
        )?;
        length = add_optional_size(
            length,
            self.fields.maximum_health.is_some(),
            4,
            "party maximum health",
        )?;
        length = add_optional_size(
            length,
            self.fields.power_type.is_some(),
            1,
            "party power type",
        )?;
        length = add_optional_size(
            length,
            self.fields.current_power.is_some(),
            2,
            "party current power",
        )?;
        length = add_optional_size(
            length,
            self.fields.maximum_power.is_some(),
            2,
            "party maximum power",
        )?;
        length = add_optional_size(length, self.fields.level.is_some(), 2, "party level")?;
        length = add_optional_size(length, self.fields.zone.is_some(), 2, "party zone")?;
        length = add_optional_size(length, self.fields.position.is_some(), 4, "party position")?;
        if let Some(auras) = &self.fields.auras {
            length = checked_size_add(length, auras.encoded_len()?, "party aura block")?;
        }
        length = add_optional_size(length, self.fields.pet_guid.is_some(), 8, "party pet GUID")?;
        if let Some(name) = &self.fields.pet_name {
            length = checked_size_add(length, name.encoded_nul_len()?, "party pet name")?;
        }
        length = add_optional_size(
            length,
            self.fields.pet_model_id.is_some(),
            2,
            "party pet model",
        )?;
        length = add_optional_size(
            length,
            self.fields.pet_current_health.is_some(),
            4,
            "party pet current health",
        )?;
        length = add_optional_size(
            length,
            self.fields.pet_maximum_health.is_some(),
            4,
            "party pet maximum health",
        )?;
        length = add_optional_size(
            length,
            self.fields.pet_power_type.is_some(),
            1,
            "party pet power type",
        )?;
        length = add_optional_size(
            length,
            self.fields.pet_current_power.is_some(),
            2,
            "party pet current power",
        )?;
        length = add_optional_size(
            length,
            self.fields.pet_maximum_power.is_some(),
            2,
            "party pet maximum power",
        )?;
        if let Some(auras) = &self.fields.pet_auras {
            length = checked_size_add(length, auras.encoded_len()?, "party pet aura block")?;
        }
        add_optional_size(
            length,
            self.fields.vehicle_seat.is_some(),
            4,
            "party vehicle seat",
        )
    }

    fn write(&self, writer: &mut Writer) -> Result<(), GroupError> {
        self.guid.write_packed(writer)?;
        writer.write_u32_le(self.mask)?;
        write_fields(writer, &self.fields)
    }
}

/// Ordinary party-member update (`SMSG_PARTY_MEMBER_STATS`, S→C, `0x007E`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPartyMemberStats {
    /// Validated mask-selected party statistics.
    pub payload: PartyMemberStats,
}

impl SmsgPartyMemberStats {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x007E;

    /// Decodes packed GUID, raw mask, and each mask-selected field.
    ///
    /// # Errors
    /// Returns truncation, malformed aura count, missing string terminator,
    /// trailing bytes, allocation, or field-mask errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        Ok(Self {
            payload: PartyMemberStats::decode(reader)?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns checked size-overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        self.payload.encoded_len()
    }

    /// Encodes packed GUID, raw mask, and mask-selected fields.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.payload.write(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Full party-member response (`SMSG_PARTY_MEMBER_STATS_FULL`, S→C, `0x02F2`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPartyMemberStatsFull {
    /// Raw leading byte consumed by native full-response handler.
    pub leading_byte: u8,
    /// Validated mask-selected party statistics.
    pub payload: PartyMemberStats,
}

impl SmsgPartyMemberStatsFull {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02F2;

    /// Decodes leading byte, packed GUID, raw mask, and conditional fields.
    ///
    /// # Errors
    /// Returns truncation, malformed aura count, missing string terminator,
    /// trailing bytes, allocation, or field-mask errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let leading_byte = reader.read_u8()?;
        let payload = PartyMemberStats::decode(reader)?;
        Ok(Self {
            leading_byte,
            payload,
        })
    }

    /// Returns exact body length including leading byte.
    ///
    /// # Errors
    /// Returns checked size-overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        checked_size_add(self.payload.encoded_len()?, 1, "full party stats prefix")
    }

    /// Encodes raw leading byte followed by shared payload.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.leading_byte)?;
        self.payload.write(&mut writer)?;
        Ok(writer.finish())
    }
}

fn validate_fields(mask: u32, fields: &PartyMemberStatsFields) -> Result<(), GroupError> {
    for (bit, present, name) in [
        (STATUS, fields.status.is_some(), "status"),
        (CUR_HP, fields.current_health.is_some(), "current health"),
        (MAX_HP, fields.maximum_health.is_some(), "maximum health"),
        (POWER_TYPE, fields.power_type.is_some(), "power type"),
        (CUR_POWER, fields.current_power.is_some(), "current power"),
        (MAX_POWER, fields.maximum_power.is_some(), "maximum power"),
        (LEVEL, fields.level.is_some(), "level"),
        (ZONE, fields.zone.is_some(), "zone"),
        (POSITION, fields.position.is_some(), "position"),
        (AURAS, fields.auras.is_some(), "auras"),
        (PET_GUID, fields.pet_guid.is_some(), "pet GUID"),
        (PET_NAME, fields.pet_name.is_some(), "pet name"),
        (PET_MODEL_ID, fields.pet_model_id.is_some(), "pet model"),
        (
            PET_CUR_HP,
            fields.pet_current_health.is_some(),
            "pet current health",
        ),
        (
            PET_MAX_HP,
            fields.pet_maximum_health.is_some(),
            "pet maximum health",
        ),
        (
            PET_POWER_TYPE,
            fields.pet_power_type.is_some(),
            "pet power type",
        ),
        (
            PET_CUR_POWER,
            fields.pet_current_power.is_some(),
            "pet current power",
        ),
        (
            PET_MAX_POWER,
            fields.pet_maximum_power.is_some(),
            "pet maximum power",
        ),
        (PET_AURAS, fields.pet_auras.is_some(), "pet auras"),
        (VEHICLE_SEAT, fields.vehicle_seat.is_some(), "vehicle seat"),
    ] {
        if (mask & bit != 0) != present {
            return Err(GroupError::MaskFieldMismatch { field: name });
        }
    }
    Ok(())
}

fn read_fields(reader: &mut Reader<'_>, mask: u32) -> Result<PartyMemberStatsFields, GroupError> {
    let mut fields = PartyMemberStatsFields::default();
    if mask & STATUS != 0 {
        fields.status = Some(reader.read_u16_le()?);
    }
    if mask & CUR_HP != 0 {
        fields.current_health = Some(reader.read_u32_le()?);
    }
    if mask & MAX_HP != 0 {
        fields.maximum_health = Some(reader.read_u32_le()?);
    }
    if mask & POWER_TYPE != 0 {
        fields.power_type = Some(reader.read_u8()?);
    }
    if mask & CUR_POWER != 0 {
        fields.current_power = Some(reader.read_u16_le()?);
    }
    if mask & MAX_POWER != 0 {
        fields.maximum_power = Some(reader.read_u16_le()?);
    }
    if mask & LEVEL != 0 {
        fields.level = Some(reader.read_u16_le()?);
    }
    if mask & ZONE != 0 {
        fields.zone = Some(reader.read_u16_le()?);
    }
    if mask & POSITION != 0 {
        fields.position = Some((reader.read_u16_le()?, reader.read_u16_le()?));
    }
    if mask & AURAS != 0 {
        fields.auras = Some(PartyAuraSet::read(reader)?);
    }
    if mask & PET_GUID != 0 {
        fields.pet_guid = Some(Guid::read_full(reader)?);
    }
    if mask & PET_NAME != 0 {
        fields.pet_name = Some(WireCString::try_from_bytes(
            WireCString::read_terminated_bytes(reader)?,
        )?);
    }
    if mask & PET_MODEL_ID != 0 {
        fields.pet_model_id = Some(reader.read_u16_le()?);
    }
    if mask & PET_CUR_HP != 0 {
        fields.pet_current_health = Some(reader.read_u32_le()?);
    }
    if mask & PET_MAX_HP != 0 {
        fields.pet_maximum_health = Some(reader.read_u32_le()?);
    }
    if mask & PET_POWER_TYPE != 0 {
        fields.pet_power_type = Some(reader.read_u8()?);
    }
    if mask & PET_CUR_POWER != 0 {
        fields.pet_current_power = Some(reader.read_u16_le()?);
    }
    if mask & PET_MAX_POWER != 0 {
        fields.pet_maximum_power = Some(reader.read_u16_le()?);
    }
    if mask & PET_AURAS != 0 {
        fields.pet_auras = Some(PartyAuraSet::read(reader)?);
    }
    if mask & VEHICLE_SEAT != 0 {
        fields.vehicle_seat = Some(reader.read_u32_le()?);
    }
    Ok(fields)
}

fn write_fields(writer: &mut Writer, fields: &PartyMemberStatsFields) -> Result<(), GroupError> {
    if let Some(value) = fields.status {
        writer.write_u16_le(value)?;
    }
    if let Some(value) = fields.current_health {
        writer.write_u32_le(value)?;
    }
    if let Some(value) = fields.maximum_health {
        writer.write_u32_le(value)?;
    }
    if let Some(value) = fields.power_type {
        writer.write_u8(value)?;
    }
    if let Some(value) = fields.current_power {
        writer.write_u16_le(value)?;
    }
    if let Some(value) = fields.maximum_power {
        writer.write_u16_le(value)?;
    }
    if let Some(value) = fields.level {
        writer.write_u16_le(value)?;
    }
    if let Some(value) = fields.zone {
        writer.write_u16_le(value)?;
    }
    if let Some((x, y)) = fields.position {
        writer.write_u16_le(x)?;
        writer.write_u16_le(y)?;
    }
    if let Some(auras) = &fields.auras {
        auras.write(writer)?;
    }
    if let Some(guid) = fields.pet_guid {
        writer.write_u64_le(guid.value())?;
    }
    if let Some(name) = &fields.pet_name {
        name.write_terminated(writer)?;
    }
    if let Some(value) = fields.pet_model_id {
        writer.write_u16_le(value)?;
    }
    if let Some(value) = fields.pet_current_health {
        writer.write_u32_le(value)?;
    }
    if let Some(value) = fields.pet_maximum_health {
        writer.write_u32_le(value)?;
    }
    if let Some(value) = fields.pet_power_type {
        writer.write_u8(value)?;
    }
    if let Some(value) = fields.pet_current_power {
        writer.write_u16_le(value)?;
    }
    if let Some(value) = fields.pet_maximum_power {
        writer.write_u16_le(value)?;
    }
    if let Some(auras) = &fields.pet_auras {
        auras.write(writer)?;
    }
    if let Some(value) = fields.vehicle_seat {
        writer.write_u32_le(value)?;
    }
    Ok(())
}

fn add_optional_size(
    current: usize,
    present: bool,
    amount: usize,
    field: &'static str,
) -> Result<usize, GroupError> {
    if present {
        checked_size_add(current, amount, field)
    } else {
        Ok(current)
    }
}

fn checked_size_add(
    current: usize,
    amount: usize,
    field: &'static str,
) -> Result<usize, GroupError> {
    current
        .checked_add(amount)
        .ok_or(WriteError::LengthOverflow { field }.into())
}
