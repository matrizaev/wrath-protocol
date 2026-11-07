//! Threat-list notifications (`0x0482`–`0x0485`, S→C).

use super::CombatLogError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One packed-GUID target and its raw threat word in a threat update.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ThreatUpdateUnit {
    unit: Guid,
    threat: u32,
}

impl ThreatUpdateUnit {
    /// Creates one threat record without interpreting threat as aggro policy.
    pub const fn new(unit: Guid, threat: u32) -> Self {
        Self { unit, threat }
    }

    /// Returns target GUID.
    pub const fn unit(self) -> Guid {
        self.unit
    }

    /// Returns raw threat value.
    #[must_use]
    pub const fn threat(self) -> u32 {
        self.threat
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        Ok(Self::new(Guid::read_packed(reader)?, reader.read_u32_le()?))
    }

    fn write(self, writer: &mut Writer) -> Result<(), CombatLogError> {
        self.unit.write_packed(writer)?;
        writer.write_u32_le(self.threat)?;
        Ok(())
    }

    fn encoded_len(self) -> Result<usize, CombatLogError> {
        checked_add(self.unit.encoded_packed_len(), 4, "threat record")
    }
}

/// `SMSG_THREAT_UPDATE` (`0x0483`): unit, u32 record count, then threat records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgThreatUpdate {
    unit: Guid,
    units: Vec<ThreatUpdateUnit>,
}

impl SmsgThreatUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0483;

    /// Constructs a threat update after validating count width.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn try_new(unit: Guid, units: Vec<ThreatUpdateUnit>) -> Result<Self, CombatLogError> {
        wire_count(units.len(), "threat update record count")?;
        Ok(Self { unit, units })
    }

    /// Returns the unit whose threat list changed.
    pub const fn unit(&self) -> Guid {
        self.unit
    }

    /// Borrows ordered threat records.
    #[must_use]
    pub fn units(&self) -> &[ThreatUpdateUnit] {
        &self.units
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let unit = Guid::read_packed(reader)?;
        let units = read_units(reader)?;
        Self::try_new(unit, units)
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        wire_count(self.units.len(), "threat update record count")?;
        checked_add(
            checked_add(self.unit.encoded_packed_len(), 4, "threat update header")?,
            units_len(&self.units)?,
            "threat update body",
        )
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        writer.write_u32_le(wire_count(self.units.len(), "threat update record count")?)?;
        write_units(&self.units, &mut writer)?;
        Ok(writer.finish())
    }
}

/// `SMSG_HIGHEST_THREAT_UPDATE` (`0x0482`): owner, new victim, count and records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgHighestThreatUpdate {
    unit: Guid,
    new_victim: Guid,
    units: Vec<ThreatUpdateUnit>,
}

impl SmsgHighestThreatUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0482;

    /// Constructs a highest-threat update after validating count width.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if record count exceeds u32 width.
    pub fn try_new(
        unit: Guid,
        new_victim: Guid,
        units: Vec<ThreatUpdateUnit>,
    ) -> Result<Self, CombatLogError> {
        wire_count(units.len(), "highest-threat record count")?;
        Ok(Self {
            unit,
            new_victim,
            units,
        })
    }

    /// Returns the unit whose threat list changed.
    pub const fn unit(&self) -> Guid {
        self.unit
    }

    /// Returns newly selected victim GUID.
    pub const fn new_victim(&self) -> Guid {
        self.new_victim
    }

    /// Borrows ordered threat records.
    #[must_use]
    pub fn units(&self) -> &[ThreatUpdateUnit] {
        &self.units
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        let unit = Guid::read_packed(reader)?;
        let new_victim = Guid::read_packed(reader)?;
        let units = read_units(reader)?;
        Self::try_new(unit, new_victim, units)
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        wire_count(self.units.len(), "highest-threat record count")?;
        let header = checked_add(
            checked_add(
                self.unit.encoded_packed_len(),
                self.new_victim.encoded_packed_len(),
                "highest-threat GUIDs",
            )?,
            4,
            "highest-threat count",
        )?;
        checked_add(header, units_len(&self.units)?, "highest-threat body")
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        self.new_victim.write_packed(&mut writer)?;
        writer.write_u32_le(wire_count(self.units.len(), "highest-threat record count")?)?;
        write_units(&self.units, &mut writer)?;
        Ok(writer.finish())
    }
}

/// `SMSG_THREAT_REMOVE` (`0x0484`): unit and removed victim packed GUIDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgThreatRemove {
    unit: Guid,
    victim: Guid,
}

impl SmsgThreatRemove {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0484;

    /// Creates one threat-removal notification.
    pub const fn new(unit: Guid, victim: Guid) -> Self {
        Self { unit, victim }
    }

    /// Returns unit whose threat list changed.
    pub const fn unit(self) -> Guid {
        self.unit
    }

    /// Returns removed victim GUID.
    pub const fn victim(self) -> Guid {
        self.victim
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        Ok(Self::new(
            Guid::read_packed(reader)?,
            Guid::read_packed(reader)?,
        ))
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encoded_body_len(self) -> Result<usize, CombatLogError> {
        checked_add(
            self.unit.encoded_packed_len(),
            self.victim.encoded_packed_len(),
            "threat removal GUIDs",
        )
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.unit.write_packed(&mut writer)?;
        self.victim.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}

/// `SMSG_THREAT_CLEAR` (`0x0485`): one unit packed GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgThreatClear {
    unit: Guid,
}

impl SmsgThreatClear {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0485;

    /// Creates one threat-clear notification.
    pub const fn new(unit: Guid) -> Self {
        Self { unit }
    }

    /// Returns unit whose threat list is cleared.
    pub const fn unit(self) -> Guid {
        self.unit
    }

    /// Decodes one complete body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatLogError> {
        Ok(Self::new(Guid::read_packed(reader)?))
    }

    /// Returns exact encoded body length.
    #[must_use]
    pub fn encoded_body_len(self) -> usize {
        self.unit.encoded_packed_len()
    }

    /// Encodes body without opcode or frame header.
    ///
    /// # Errors
    /// Returns an error for malformed input, checked-size failure, or allocation failure.
    pub fn encode_body(self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        self.unit.write_packed(&mut writer)?;
        Ok(writer.finish())
    }
}

fn read_units(reader: &mut Reader<'_>) -> Result<Vec<ThreatUpdateUnit>, CombatLogError> {
    let count_word = reader.read_u32_le()?;
    let count = usize::try_from(count_word).map_err(|_| CombatLogError::LengthOverflow {
        field: "threat update record count",
    })?;
    let minimum_bytes = count.checked_mul(5).ok_or(CombatLogError::LengthOverflow {
        field: "minimum threat update record bytes",
    })?;
    reader.require_remaining(minimum_bytes)?;

    let mut units = Vec::new();
    units
        .try_reserve_exact(count)
        .map_err(|source| crate::codec::ReadError::Allocation { source })?;
    for _ in 0..count {
        units.push(ThreatUpdateUnit::read(reader)?);
    }
    Ok(units)
}

fn write_units(units: &[ThreatUpdateUnit], writer: &mut Writer) -> Result<(), CombatLogError> {
    for unit in units {
        unit.write(writer)?;
    }
    Ok(())
}

fn units_len(units: &[ThreatUpdateUnit]) -> Result<usize, CombatLogError> {
    units.iter().try_fold(0_usize, |length, unit| {
        checked_add(length, unit.encoded_len()?, "threat update records")
    })
}

fn wire_count(count: usize, field: &'static str) -> Result<u32, CombatLogError> {
    u32::try_from(count).map_err(|_| CombatLogError::LengthOverflow { field })
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, CombatLogError> {
    total
        .checked_add(amount)
        .ok_or(CombatLogError::LengthOverflow { field })
}
