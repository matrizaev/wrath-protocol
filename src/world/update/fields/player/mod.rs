use super::{ObjectFields, ObjectFieldsMut, UnitFields, UnitFieldsMut, UpdateFields};

mod player_fields_0;
mod player_fields_1;
mod player_fields_2;
mod player_fields_3;
mod player_fields_4;

/// One `PLAYER_VISIBLE_ITEM` record.
///
/// Wire record is one u32 entry ID followed by one u32 containing two
/// little-endian u16 enchantment values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VisibleItemValue {
    /// Raw item entry ID bits.
    pub entry_id: u32,
    /// Low u16 then high u16 from packed enchantment word.
    pub enchantments: [u16; 2],
}

/// One three-word `PLAYER_SKILL_INFO` record.
///
/// Every word contains two little-endian u16 values. `skill` remains raw u16
/// rather than an enum so unknown identifiers survive unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkillInfoValue {
    /// Raw skill identifier.
    pub skill: u16,
    /// Skill step.
    pub skill_step: u16,
    /// Minimum skill value.
    pub minimum: u16,
    /// Maximum skill value.
    pub maximum: u16,
    /// Permanent bonus.
    pub permanent_bonus: u16,
    /// Temporary bonus.
    pub temporary_bonus: u16,
}

const fn unpack_shorts(value: u32) -> [u16; 2] {
    let [first_low, first_high, second_low, second_high] = value.to_le_bytes();
    [
        u16::from_le_bytes([first_low, first_high]),
        u16::from_le_bytes([second_low, second_high]),
    ]
}

fn pack_shorts(first: u16, second: u16) -> u32 {
    u32::from(first) | (u32::from(second) << 16)
}

/// Immutable player update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct PlayerFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> PlayerFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Returns inherited Object fields at their absolute native indices.
    pub fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }

    /// Returns inherited Unit fields at their absolute native indices.
    pub fn unit_fields(&self) -> UnitFields<'_> {
        UnitFields::new(self.fields)
    }
}

/// Mutable player update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct PlayerFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> PlayerFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> PlayerFields<'_> {
        PlayerFields::new(self.fields)
    }

    /// Returns mutable inherited Object fields at their absolute native indices.
    pub fn object_fields(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self.fields)
    }

    /// Returns mutable inherited Unit fields at their absolute native indices.
    pub fn unit_fields(&mut self) -> UnitFieldsMut<'_> {
        UnitFieldsMut::new(self.fields)
    }
}

impl UpdateFields {
    /// Borrows immutable player field accessors.
    pub const fn player_fields(&self) -> PlayerFields<'_> {
        PlayerFields::new(self)
    }

    /// Borrows mutable player field accessors.
    pub fn player_fields_mut(&mut self) -> PlayerFieldsMut<'_> {
        PlayerFieldsMut::new(self)
    }
}
