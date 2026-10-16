use super::super::{
    UpdateFieldError, array_index, field_index, write_bytes, write_float, write_i32, write_shorts,
};
use super::UnitFieldsMut;
use crate::types::F32Bits;

impl UnitFieldsMut<'_> {
    /// Sets raw `UNIT_PETNEXTLEVELEXP` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_petnextlevelexp(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(78), value)
    }

    /// Sets raw `UNIT_DYNAMIC_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_dynamic_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(79), value)
    }

    /// Sets raw `UNIT_MOD_CAST_SPEED` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_mod_cast_speed(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(80), value)
    }

    /// Sets raw `UNIT_CREATED_BY_SPELL` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_created_by_spell(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(81), value)
    }

    /// Sets raw `UNIT_NPC_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_npc_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(82), value)
    }

    /// Sets raw `UNIT_NPC_EMOTESTATE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_npc_emotestate(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(83), value)
    }

    /// Sets raw `UNIT_STRENGTH` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_strength(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(84), value)
    }

    /// Sets raw `UNIT_AGILITY` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_agility(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(85), value)
    }

    /// Sets raw `UNIT_STAMINA` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_stamina(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(86), value)
    }

    /// Sets raw `UNIT_INTELLECT` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_intellect(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(87), value)
    }

    /// Sets raw `UNIT_SPIRIT` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_spirit(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(88), value)
    }

    /// Sets raw `UNIT_POSSTAT0` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_posstat0(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(89), value)
    }

    /// Sets raw `UNIT_POSSTAT1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_posstat1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(90), value)
    }

    /// Sets raw `UNIT_POSSTAT2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_posstat2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(91), value)
    }

    /// Sets raw `UNIT_POSSTAT3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_posstat3(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(92), value)
    }

    /// Sets raw `UNIT_POSSTAT4` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_posstat4(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(93), value)
    }

    /// Sets raw `UNIT_NEGSTAT0` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_negstat0(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(94), value)
    }

    /// Sets raw `UNIT_NEGSTAT1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_negstat1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(95), value)
    }

    /// Sets raw `UNIT_NEGSTAT2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_negstat2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(96), value)
    }

    /// Sets raw `UNIT_NEGSTAT3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_negstat3(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(97), value)
    }

    /// Sets raw `UNIT_NEGSTAT4` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_negstat4(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(98), value)
    }

    /// Sets `UNIT_RESISTANCES` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_resistances(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(99, index, 7, 1, "UNIT_RESISTANCES")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `UNIT_RESISTANCEBUFFMODSPOSITIVE` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_resistancebuffmodspositive(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(106, index, 7, 1, "UNIT_RESISTANCEBUFFMODSPOSITIVE")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `UNIT_RESISTANCEBUFFMODSNEGATIVE` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_resistancebuffmodsnegative(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(113, index, 7, 1, "UNIT_RESISTANCEBUFFMODSNEGATIVE")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `UNIT_BASE_MANA` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_base_mana(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(120), value)
    }

    /// Sets raw `UNIT_BASE_HEALTH` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_base_health(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(121), value)
    }

    /// Sets raw `UNIT_BYTES_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_bytes_2(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(122), value)
    }

    /// Sets raw `UNIT_ATTACK_POWER` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_attack_power(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(123), value)
    }

    /// Sets raw `UNIT_ATTACK_POWER_MODS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_attack_power_mods(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(124), value)
    }

    /// Sets raw `UNIT_ATTACK_POWER_MULTIPLIER` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_attack_power_multiplier(
        &mut self,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(125), value)
    }

    /// Sets raw `UNIT_RANGED_ATTACK_POWER` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_ranged_attack_power(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(126), value)
    }

    /// Sets raw `UNIT_RANGED_ATTACK_POWER_MODS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_ranged_attack_power_mods(
        &mut self,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(127), value)
    }

    /// Sets raw `UNIT_RANGED_ATTACK_POWER_MULTIPLIER` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_ranged_attack_power_multiplier(
        &mut self,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(128), value)
    }

    /// Sets raw `UNIT_MINRANGEDDAMAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_minrangeddamage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(129), value)
    }

    /// Sets raw `UNIT_MAXRANGEDDAMAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxrangeddamage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(130), value)
    }

    /// Sets `UNIT_POWER_COST_MODIFIER` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power_cost_modifier(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(131, index, 7, 1, "UNIT_POWER_COST_MODIFIER")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `UNIT_POWER_COST_MULTIPLIER` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_power_cost_multiplier(
        &mut self,
        index: usize,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(138, index, 7, 1, "UNIT_POWER_COST_MULTIPLIER")?;
        write_float(self.fields, index, value)
    }

    /// Sets raw `UNIT_MAXHEALTHMODIFIER` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_maxhealthmodifier(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(145), value)
    }

    /// Sets raw `UNIT_HOVERHEIGHT` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_unit_hoverheight(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(146), value)
    }
}
