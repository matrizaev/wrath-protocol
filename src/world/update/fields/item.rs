use super::{
    ObjectFields, ObjectFieldsMut, UpdateFieldError, UpdateFields, array_index, field_index,
    read_guid, read_i32, read_shorts, write_guid, write_i32, write_shorts,
};
use crate::types::Guid;

/// Immutable item update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ItemFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> ItemFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Returns inherited object fields using absolute native indices.
    pub fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }

    /// Reads complete `ITEM_OWNER` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_owner(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(6))
    }

    /// Reads complete `ITEM_CONTAINED` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_contained(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(8))
    }

    /// Reads complete `ITEM_CREATOR` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_creator(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(10))
    }

    /// Reads complete `ITEM_GIFTCREATOR` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_giftcreator(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(12))
    }

    /// Reads raw `ITEM_STACK_COUNT` value.
    #[must_use]
    pub fn item_stack_count(&self) -> Option<i32> {
        read_i32(self.fields, field_index(14))
    }

    /// Reads raw `ITEM_DURATION` value.
    #[must_use]
    pub fn item_duration(&self) -> Option<i32> {
        read_i32(self.fields, field_index(15))
    }

    /// Reads `ITEM_SPELL_CHARGES` element; 5 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_spell_charges(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(16, index, 5, 1, "ITEM_SPELL_CHARGES")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_FLAGS` value.
    #[must_use]
    pub fn item_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(21))
    }

    /// Reads `ITEM_ENCHANTMENT_1_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_1_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(22, index, 2, 1, "ITEM_ENCHANTMENT_1_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_1_3` value.
    #[must_use]
    pub fn item_enchantment_1_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(24))
    }

    /// Reads `ITEM_ENCHANTMENT_2_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_2_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(25, index, 2, 1, "ITEM_ENCHANTMENT_2_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_2_3` value.
    #[must_use]
    pub fn item_enchantment_2_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(27))
    }

    /// Reads `ITEM_ENCHANTMENT_3_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_3_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(28, index, 2, 1, "ITEM_ENCHANTMENT_3_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_3_3` value.
    #[must_use]
    pub fn item_enchantment_3_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(30))
    }

    /// Reads `ITEM_ENCHANTMENT_4_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_4_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(31, index, 2, 1, "ITEM_ENCHANTMENT_4_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_4_3` value.
    #[must_use]
    pub fn item_enchantment_4_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(33))
    }

    /// Reads `ITEM_ENCHANTMENT_5_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_5_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(34, index, 2, 1, "ITEM_ENCHANTMENT_5_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_5_3` value.
    #[must_use]
    pub fn item_enchantment_5_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(36))
    }

    /// Reads `ITEM_ENCHANTMENT_6_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_6_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(37, index, 2, 1, "ITEM_ENCHANTMENT_6_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_6_3` value.
    #[must_use]
    pub fn item_enchantment_6_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(39))
    }

    /// Reads `ITEM_ENCHANTMENT_7_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_7_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(40, index, 2, 1, "ITEM_ENCHANTMENT_7_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_7_3` value.
    #[must_use]
    pub fn item_enchantment_7_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(42))
    }

    /// Reads `ITEM_ENCHANTMENT_8_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_8_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(43, index, 2, 1, "ITEM_ENCHANTMENT_8_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_8_3` value.
    #[must_use]
    pub fn item_enchantment_8_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(45))
    }

    /// Reads `ITEM_ENCHANTMENT_9_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_9_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(46, index, 2, 1, "ITEM_ENCHANTMENT_9_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_9_3` value.
    #[must_use]
    pub fn item_enchantment_9_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(48))
    }

    /// Reads `ITEM_ENCHANTMENT_10_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_10_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(49, index, 2, 1, "ITEM_ENCHANTMENT_10_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_10_3` value.
    #[must_use]
    pub fn item_enchantment_10_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(51))
    }

    /// Reads `ITEM_ENCHANTMENT_11_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_11_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(52, index, 2, 1, "ITEM_ENCHANTMENT_11_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_11_3` value.
    #[must_use]
    pub fn item_enchantment_11_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(54))
    }

    /// Reads `ITEM_ENCHANTMENT_12_1` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn item_enchantment_12_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(55, index, 2, 1, "ITEM_ENCHANTMENT_12_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `ITEM_ENCHANTMENT_12_3` value.
    #[must_use]
    pub fn item_enchantment_12_3(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(57))
    }

    /// Reads raw `ITEM_PROPERTY_SEED` value.
    #[must_use]
    pub fn item_property_seed(&self) -> Option<i32> {
        read_i32(self.fields, field_index(58))
    }

    /// Reads raw `ITEM_RANDOM_PROPERTIES_ID` value.
    #[must_use]
    pub fn item_random_properties_id(&self) -> Option<i32> {
        read_i32(self.fields, field_index(59))
    }

    /// Reads raw `ITEM_DURABILITY` value.
    #[must_use]
    pub fn item_durability(&self) -> Option<i32> {
        read_i32(self.fields, field_index(60))
    }

    /// Reads raw `ITEM_MAXDURABILITY` value.
    #[must_use]
    pub fn item_maxdurability(&self) -> Option<i32> {
        read_i32(self.fields, field_index(61))
    }

    /// Reads raw `ITEM_CREATE_PLAYED_TIME` value.
    #[must_use]
    pub fn item_create_played_time(&self) -> Option<i32> {
        read_i32(self.fields, field_index(62))
    }
}

/// Mutable item update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct ItemFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> ItemFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> ItemFields<'_> {
        ItemFields::new(self.fields)
    }

    /// Returns mutable inherited object fields using absolute native indices.
    pub fn object_fields(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self.fields)
    }

    /// Sets complete `ITEM_OWNER` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_owner(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(6), value)
    }

    /// Sets complete `ITEM_CONTAINED` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_contained(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(8), value)
    }

    /// Sets complete `ITEM_CREATOR` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_creator(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(10), value)
    }

    /// Sets complete `ITEM_GIFTCREATOR` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_giftcreator(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(12), value)
    }

    /// Sets raw `ITEM_STACK_COUNT` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_stack_count(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(14), value)
    }

    /// Sets raw `ITEM_DURATION` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_duration(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(15), value)
    }

    /// Sets `ITEM_SPELL_CHARGES` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_spell_charges(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(16, index, 5, 1, "ITEM_SPELL_CHARGES")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(21), value)
    }

    /// Sets `ITEM_ENCHANTMENT_1_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_1_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(22, index, 2, 1, "ITEM_ENCHANTMENT_1_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_1_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_1_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(24), value)
    }

    /// Sets `ITEM_ENCHANTMENT_2_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_2_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(25, index, 2, 1, "ITEM_ENCHANTMENT_2_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_2_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_2_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(27), value)
    }

    /// Sets `ITEM_ENCHANTMENT_3_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_3_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(28, index, 2, 1, "ITEM_ENCHANTMENT_3_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_3_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_3_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(30), value)
    }

    /// Sets `ITEM_ENCHANTMENT_4_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_4_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(31, index, 2, 1, "ITEM_ENCHANTMENT_4_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_4_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_4_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(33), value)
    }

    /// Sets `ITEM_ENCHANTMENT_5_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_5_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(34, index, 2, 1, "ITEM_ENCHANTMENT_5_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_5_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_5_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(36), value)
    }

    /// Sets `ITEM_ENCHANTMENT_6_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_6_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(37, index, 2, 1, "ITEM_ENCHANTMENT_6_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_6_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_6_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(39), value)
    }

    /// Sets `ITEM_ENCHANTMENT_7_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_7_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(40, index, 2, 1, "ITEM_ENCHANTMENT_7_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_7_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_7_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(42), value)
    }

    /// Sets `ITEM_ENCHANTMENT_8_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_8_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(43, index, 2, 1, "ITEM_ENCHANTMENT_8_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_8_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_8_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(45), value)
    }

    /// Sets `ITEM_ENCHANTMENT_9_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_9_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(46, index, 2, 1, "ITEM_ENCHANTMENT_9_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_9_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_9_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(48), value)
    }

    /// Sets `ITEM_ENCHANTMENT_10_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_10_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(49, index, 2, 1, "ITEM_ENCHANTMENT_10_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_10_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_10_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(51), value)
    }

    /// Sets `ITEM_ENCHANTMENT_11_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_11_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(52, index, 2, 1, "ITEM_ENCHANTMENT_11_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_11_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_11_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(54), value)
    }

    /// Sets `ITEM_ENCHANTMENT_12_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_12_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(55, index, 2, 1, "ITEM_ENCHANTMENT_12_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `ITEM_ENCHANTMENT_12_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_enchantment_12_3(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(57), value)
    }

    /// Sets raw `ITEM_PROPERTY_SEED` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_property_seed(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(58), value)
    }

    /// Sets raw `ITEM_RANDOM_PROPERTIES_ID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_random_properties_id(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(59), value)
    }

    /// Sets raw `ITEM_DURABILITY` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_durability(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(60), value)
    }

    /// Sets raw `ITEM_MAXDURABILITY` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_maxdurability(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(61), value)
    }

    /// Sets raw `ITEM_CREATE_PLAYED_TIME` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_item_create_played_time(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(62), value)
    }
}

impl UpdateFields {
    /// Borrows immutable item field accessors.
    pub const fn item_fields(&self) -> ItemFields<'_> {
        ItemFields::new(self)
    }

    /// Borrows mutable item field accessors.
    pub fn item_fields_mut(&mut self) -> ItemFieldsMut<'_> {
        ItemFieldsMut::new(self)
    }
}
