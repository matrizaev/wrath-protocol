use super::super::{
    UpdateFieldError, array_index, field_index, write_bytes, write_float, write_guid, write_i32,
};
use super::UnitFieldsMut;
use crate::types::{F32Bits, Guid};

impl UnitFieldsMut<'_> {
    /// Sets complete `UNIT_CHARM` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_charm(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(6), value)
    }

    /// Sets complete `UNIT_SUMMON` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_summon(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(8), value)
    }

    /// Sets complete `UNIT_CRITTER` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_critter(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(10), value)
    }

    /// Sets complete `UNIT_CHARMEDBY` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_charmedby(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(12), value)
    }

    /// Sets complete `UNIT_SUMMONEDBY` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_summonedby(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(14), value)
    }

    /// Sets complete `UNIT_CREATEDBY` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_createdby(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(16), value)
    }

    /// Sets complete `UNIT_TARGET` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_target(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(18), value)
    }

    /// Sets complete `UNIT_CHANNEL_OBJECT` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_channel_object(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(20), value)
    }

    /// Sets raw `UNIT_CHANNEL_SPELL` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_channel_spell(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(22), value)
    }

    /// Sets raw `UNIT_BYTES_0` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_bytes_0(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(23), value)
    }

    /// Sets raw `UNIT_HEALTH` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_health(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(24), value)
    }

    /// Sets raw `UNIT_POWER1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(25), value)
    }

    /// Sets raw `UNIT_POWER2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(26), value)
    }

    /// Sets raw `UNIT_POWER3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power3(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(27), value)
    }

    /// Sets raw `UNIT_POWER4` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power4(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(28), value)
    }

    /// Sets raw `UNIT_POWER5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(29), value)
    }

    /// Sets raw `UNIT_POWER6` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power6(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(30), value)
    }

    /// Sets raw `UNIT_POWER7` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power7(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(31), value)
    }

    /// Sets raw `UNIT_MAXHEALTH` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxhealth(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(32), value)
    }

    /// Sets raw `UNIT_MAXPOWER1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxpower1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(33), value)
    }

    /// Sets raw `UNIT_MAXPOWER2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxpower2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(34), value)
    }

    /// Sets raw `UNIT_MAXPOWER3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxpower3(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(35), value)
    }

    /// Sets raw `UNIT_MAXPOWER4` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxpower4(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(36), value)
    }

    /// Sets raw `UNIT_MAXPOWER5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxpower5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(37), value)
    }

    /// Sets raw `UNIT_MAXPOWER6` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxpower6(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(38), value)
    }

    /// Sets raw `UNIT_MAXPOWER7` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxpower7(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(39), value)
    }

    /// Sets `UNIT_POWER_REGEN_FLAT_MODIFIER` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power_regen_flat_modifier(
        &mut self,
        index: usize,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(40, index, 7, 1, "UNIT_POWER_REGEN_FLAT_MODIFIER")?;
        write_float(self.fields, index, value)
    }

    /// Sets `UNIT_POWER_REGEN_INTERRUPTED_FLAT_MODIFIER` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power_regen_interrupted_flat_modifier(
        &mut self,
        index: usize,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(
            47,
            index,
            7,
            1,
            "UNIT_POWER_REGEN_INTERRUPTED_FLAT_MODIFIER",
        )?;
        write_float(self.fields, index, value)
    }

    /// Sets raw `UNIT_LEVEL` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_level(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(54), value)
    }

    /// Sets raw `UNIT_FACTIONTEMPLATE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_factiontemplate(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(55), value)
    }

    /// Sets `UNIT_VIRTUAL_ITEM_SLOT_ID` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_virtual_item_slot_id(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(56, index, 3, 1, "UNIT_VIRTUAL_ITEM_SLOT_ID")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `UNIT_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(59), value)
    }

    /// Sets raw `UNIT_FLAGS_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_flags_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(60), value)
    }

    /// Sets raw `UNIT_AURASTATE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_aurastate(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(61), value)
    }

    /// Sets `UNIT_BASEATTACKTIME` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_baseattacktime(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(62, index, 2, 1, "UNIT_BASEATTACKTIME")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `UNIT_RANGEDATTACKTIME` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_rangedattacktime(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(64), value)
    }

    /// Sets raw `UNIT_BOUNDINGRADIUS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_boundingradius(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(65), value)
    }

    /// Sets raw `UNIT_COMBATREACH` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_combatreach(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(66), value)
    }

    /// Sets raw `UNIT_DISPLAYID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_displayid(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(67), value)
    }

    /// Sets raw `UNIT_NATIVEDISPLAYID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_nativedisplayid(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(68), value)
    }

    /// Sets raw `UNIT_MOUNTDISPLAYID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_mountdisplayid(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(69), value)
    }

    /// Sets raw `UNIT_MINDAMAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_mindamage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(70), value)
    }

    /// Sets raw `UNIT_MAXDAMAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxdamage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(71), value)
    }

    /// Sets raw `UNIT_MINOFFHANDDAMAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_minoffhanddamage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(72), value)
    }

    /// Sets raw `UNIT_MAXOFFHANDDAMAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxoffhanddamage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(73), value)
    }

    /// Sets raw `UNIT_BYTES_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_bytes_1(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(74), value)
    }

    /// Sets raw `UNIT_PETNUMBER` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_petnumber(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(75), value)
    }

    /// Sets raw `UNIT_PET_NAME_TIMESTAMP` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_pet_name_timestamp(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(76), value)
    }

    /// Sets raw `UNIT_PETEXPERIENCE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_petexperience(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(77), value)
    }
}
