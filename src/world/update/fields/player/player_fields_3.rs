use super::super::{
    UpdateFieldError, array_index, field_index, read_bytes, read_float, read_guid, read_i32,
    read_record, write_bytes, write_float, write_guid, write_i32, write_record,
};
use super::{PlayerFields, PlayerFieldsMut, SkillInfoValue, pack_shorts, unpack_shorts};
use crate::types::{F32Bits, Guid};

impl PlayerFields<'_> {
    /// Reads complete `PLAYER_KNOWN_TITLES` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_known_titles(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(626))
    }

    /// Reads complete `PLAYER_KNOWN_TITLES1` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_known_titles1(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(628))
    }

    /// Reads complete `PLAYER_KNOWN_TITLES2` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_known_titles2(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(630))
    }

    /// Reads complete `PLAYER_KNOWN_CURRENCIES` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_known_currencies(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(632))
    }

    /// Reads raw `PLAYER_XP` value.
    #[must_use]
    pub fn player_xp(&self) -> Option<i32> {
        read_i32(self.fields, field_index(634))
    }

    /// Reads raw `PLAYER_NEXT_LEVEL_XP` value.
    #[must_use]
    pub fn player_next_level_xp(&self) -> Option<i32> {
        read_i32(self.fields, field_index(635))
    }

    /// Reads one `PLAYER_SKILL_INFO` record; 128 three-word elements.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_skill_info(
        &self,
        index: usize,
    ) -> Result<Option<SkillInfoValue>, UpdateFieldError> {
        let index = array_index(636, index, 128, 3, "PLAYER_SKILL_INFO")?;
        let Some([skill_step, minimum_maximum, bonuses]) = read_record::<3>(self.fields, index)?
        else {
            return Ok(None);
        };
        let [skill, skill_step] = unpack_shorts(skill_step);
        let [minimum, maximum] = unpack_shorts(minimum_maximum);
        let [permanent_bonus, temporary_bonus] = unpack_shorts(bonuses);
        Ok(Some(SkillInfoValue {
            skill,
            skill_step,
            minimum,
            maximum,
            permanent_bonus,
            temporary_bonus,
        }))
    }

    /// Reads raw `PLAYER_CHARACTER_POINTS1` value.
    #[must_use]
    pub fn player_character_points1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1020))
    }

    /// Reads raw `PLAYER_CHARACTER_POINTS2` value.
    #[must_use]
    pub fn player_character_points2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1021))
    }

    /// Reads raw `PLAYER_TRACK_CREATURES` value.
    #[must_use]
    pub fn player_track_creatures(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1022))
    }

    /// Reads raw `PLAYER_TRACK_RESOURCES` value.
    #[must_use]
    pub fn player_track_resources(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1023))
    }

    /// Reads raw `PLAYER_BLOCK_PERCENTAGE` value.
    #[must_use]
    pub fn player_block_percentage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1024))
    }

    /// Reads raw `PLAYER_DODGE_PERCENTAGE` value.
    #[must_use]
    pub fn player_dodge_percentage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1025))
    }

    /// Reads raw `PLAYER_PARRY_PERCENTAGE` value.
    #[must_use]
    pub fn player_parry_percentage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1026))
    }

    /// Reads raw `PLAYER_EXPERTISE` value.
    #[must_use]
    pub fn player_expertise(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1027))
    }

    /// Reads raw `PLAYER_OFFHAND_EXPERTISE` value.
    #[must_use]
    pub fn player_offhand_expertise(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1028))
    }

    /// Reads raw `PLAYER_CRIT_PERCENTAGE` value.
    #[must_use]
    pub fn player_crit_percentage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1029))
    }

    /// Reads raw `PLAYER_RANGED_CRIT_PERCENTAGE` value.
    #[must_use]
    pub fn player_ranged_crit_percentage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1030))
    }

    /// Reads raw `PLAYER_OFFHAND_CRIT_PERCENTAGE` value.
    #[must_use]
    pub fn player_offhand_crit_percentage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1031))
    }

    /// Reads `PLAYER_SPELL_CRIT_PERCENTAGE1` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_spell_crit_percentage1(
        &self,
        index: usize,
    ) -> Result<Option<F32Bits>, UpdateFieldError> {
        let index = array_index(1032, index, 7, 1, "PLAYER_SPELL_CRIT_PERCENTAGE1")?;
        Ok(read_float(self.fields, index))
    }

    /// Reads raw `PLAYER_SHIELD_BLOCK` value.
    #[must_use]
    pub fn player_shield_block(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1039))
    }

    /// Reads raw `PLAYER_SHIELD_BLOCK_CRIT_PERCENTAGE` value.
    #[must_use]
    pub fn player_shield_block_crit_percentage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1040))
    }

    /// Reads `PLAYER_EXPLORED_ZONES_1` element; 128 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_explored_zones_1(
        &self,
        index: usize,
    ) -> Result<Option<[u8; 4]>, UpdateFieldError> {
        let index = array_index(1041, index, 128, 1, "PLAYER_EXPLORED_ZONES_1")?;
        Ok(read_bytes(self.fields, index))
    }

    /// Reads raw `PLAYER_REST_STATE_EXPERIENCE` value.
    #[must_use]
    pub fn player_rest_state_experience(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1169))
    }

    /// Reads raw `PLAYER_COINAGE` value.
    #[must_use]
    pub fn player_coinage(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1170))
    }

    /// Reads `PLAYER_MOD_DAMAGE_DONE_POS` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_mod_damage_done_pos(
        &self,
        index: usize,
    ) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1171, index, 7, 1, "PLAYER_MOD_DAMAGE_DONE_POS")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `PLAYER_MOD_DAMAGE_DONE_NEG` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_mod_damage_done_neg(
        &self,
        index: usize,
    ) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1178, index, 7, 1, "PLAYER_MOD_DAMAGE_DONE_NEG")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `PLAYER_MOD_DAMAGE_DONE_PCT` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_mod_damage_done_pct(
        &self,
        index: usize,
    ) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1185, index, 7, 1, "PLAYER_MOD_DAMAGE_DONE_PCT")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `PLAYER_MOD_HEALING_DONE_POS` value.
    #[must_use]
    pub fn player_mod_healing_done_pos(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1192))
    }

    /// Reads raw `PLAYER_MOD_HEALING_PCT` value.
    #[must_use]
    pub fn player_mod_healing_pct(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1193))
    }

    /// Reads raw `PLAYER_MOD_HEALING_DONE_PCT` value.
    #[must_use]
    pub fn player_mod_healing_done_pct(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(1194))
    }

    /// Reads raw `PLAYER_MOD_TARGET_RESISTANCE` value.
    #[must_use]
    pub fn player_mod_target_resistance(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1195))
    }

    /// Reads raw `PLAYER_MOD_TARGET_PHYSICAL_RESISTANCE` value.
    #[must_use]
    pub fn player_mod_target_physical_resistance(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1196))
    }

    /// Reads raw `PLAYER_FEATURES` value.
    #[must_use]
    pub fn player_features(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(1197))
    }

    /// Reads raw `PLAYER_AMMO_ID` value.
    #[must_use]
    pub fn player_ammo_id(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1198))
    }

    /// Reads raw `PLAYER_SELF_RES_SPELL` value.
    #[must_use]
    pub fn player_self_res_spell(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1199))
    }

    /// Reads raw `PLAYER_PVP_MEDALS` value.
    #[must_use]
    pub fn player_pvp_medals(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1200))
    }

    /// Reads `PLAYER_BUYBACK_PRICE` element; 12 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_buyback_price(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1201, index, 12, 1, "PLAYER_BUYBACK_PRICE")?;
        Ok(read_i32(self.fields, index))
    }
}

impl PlayerFieldsMut<'_> {
    /// Sets complete `PLAYER_KNOWN_TITLES` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_known_titles(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(626), value)
    }

    /// Sets complete `PLAYER_KNOWN_TITLES1` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_known_titles1(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(628), value)
    }

    /// Sets complete `PLAYER_KNOWN_TITLES2` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_known_titles2(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(630), value)
    }

    /// Sets complete `PLAYER_KNOWN_CURRENCIES` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_known_currencies(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(632), value)
    }

    /// Sets raw `PLAYER_XP` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_xp(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(634), value)
    }

    /// Sets raw `PLAYER_NEXT_LEVEL_XP` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_next_level_xp(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(635), value)
    }

    /// Sets one `PLAYER_SKILL_INFO` record transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_skill_info(
        &mut self,
        index: usize,
        value: SkillInfoValue,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(636, index, 128, 3, "PLAYER_SKILL_INFO")?;
        write_record(
            self.fields,
            index,
            [
                pack_shorts(value.skill, value.skill_step),
                pack_shorts(value.minimum, value.maximum),
                pack_shorts(value.permanent_bonus, value.temporary_bonus),
            ],
        )
    }

    /// Sets raw `PLAYER_CHARACTER_POINTS1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_character_points1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1020), value)
    }

    /// Sets raw `PLAYER_CHARACTER_POINTS2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_character_points2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1021), value)
    }

    /// Sets raw `PLAYER_TRACK_CREATURES` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_track_creatures(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1022), value)
    }

    /// Sets raw `PLAYER_TRACK_RESOURCES` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_track_resources(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1023), value)
    }

    /// Sets raw `PLAYER_BLOCK_PERCENTAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_block_percentage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1024), value)
    }

    /// Sets raw `PLAYER_DODGE_PERCENTAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_dodge_percentage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1025), value)
    }

    /// Sets raw `PLAYER_PARRY_PERCENTAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_parry_percentage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1026), value)
    }

    /// Sets raw `PLAYER_EXPERTISE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_expertise(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1027), value)
    }

    /// Sets raw `PLAYER_OFFHAND_EXPERTISE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_offhand_expertise(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1028), value)
    }

    /// Sets raw `PLAYER_CRIT_PERCENTAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_crit_percentage(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1029), value)
    }

    /// Sets raw `PLAYER_RANGED_CRIT_PERCENTAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_ranged_crit_percentage(
        &mut self,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1030), value)
    }

    /// Sets raw `PLAYER_OFFHAND_CRIT_PERCENTAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_offhand_crit_percentage(
        &mut self,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1031), value)
    }

    /// Sets `PLAYER_SPELL_CRIT_PERCENTAGE1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_spell_crit_percentage1(
        &mut self,
        index: usize,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1032, index, 7, 1, "PLAYER_SPELL_CRIT_PERCENTAGE1")?;
        write_float(self.fields, index, value)
    }

    /// Sets raw `PLAYER_SHIELD_BLOCK` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_shield_block(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1039), value)
    }

    /// Sets raw `PLAYER_SHIELD_BLOCK_CRIT_PERCENTAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_shield_block_crit_percentage(
        &mut self,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1040), value)
    }

    /// Sets `PLAYER_EXPLORED_ZONES_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_explored_zones_1(
        &mut self,
        index: usize,
        value: [u8; 4],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1041, index, 128, 1, "PLAYER_EXPLORED_ZONES_1")?;
        write_bytes(self.fields, index, value)
    }

    /// Sets raw `PLAYER_REST_STATE_EXPERIENCE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_rest_state_experience(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1169), value)
    }

    /// Sets raw `PLAYER_COINAGE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_coinage(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1170), value)
    }

    /// Sets `PLAYER_MOD_DAMAGE_DONE_POS` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_damage_done_pos(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1171, index, 7, 1, "PLAYER_MOD_DAMAGE_DONE_POS")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `PLAYER_MOD_DAMAGE_DONE_NEG` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_damage_done_neg(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1178, index, 7, 1, "PLAYER_MOD_DAMAGE_DONE_NEG")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `PLAYER_MOD_DAMAGE_DONE_PCT` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_damage_done_pct(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1185, index, 7, 1, "PLAYER_MOD_DAMAGE_DONE_PCT")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `PLAYER_MOD_HEALING_DONE_POS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_healing_done_pos(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1192), value)
    }

    /// Sets raw `PLAYER_MOD_HEALING_PCT` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_healing_pct(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1193), value)
    }

    /// Sets raw `PLAYER_MOD_HEALING_DONE_PCT` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_healing_done_pct(
        &mut self,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(1194), value)
    }

    /// Sets raw `PLAYER_MOD_TARGET_RESISTANCE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_target_resistance(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1195), value)
    }

    /// Sets raw `PLAYER_MOD_TARGET_PHYSICAL_RESISTANCE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_mod_target_physical_resistance(
        &mut self,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1196), value)
    }

    /// Sets raw `PLAYER_FEATURES` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_features(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(1197), value)
    }

    /// Sets raw `PLAYER_AMMO_ID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_ammo_id(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1198), value)
    }

    /// Sets raw `PLAYER_SELF_RES_SPELL` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_self_res_spell(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1199), value)
    }

    /// Sets raw `PLAYER_PVP_MEDALS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_pvp_medals(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1200), value)
    }

    /// Sets `PLAYER_BUYBACK_PRICE` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_buyback_price(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1201, index, 12, 1, "PLAYER_BUYBACK_PRICE")?;
        write_i32(self.fields, index, value)
    }
}
