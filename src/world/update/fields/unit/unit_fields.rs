use super::super::{
    UpdateFieldError, array_index, field_index, read_bytes, read_float, read_guid, read_i32,
    read_shorts,
};
use super::UnitFields;
use crate::types::{F32Bits, Guid};

impl UnitFields<'_> {
    /// Reads complete `UNIT_CHARM` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_charm(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(6))
    }

    /// Reads complete `UNIT_SUMMON` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_summon(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(8))
    }

    /// Reads complete `UNIT_CRITTER` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_critter(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(10))
    }

    /// Reads complete `UNIT_CHARMEDBY` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_charmedby(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(12))
    }

    /// Reads complete `UNIT_SUMMONEDBY` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_summonedby(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(14))
    }

    /// Reads complete `UNIT_CREATEDBY` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_createdby(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(16))
    }

    /// Reads complete `UNIT_TARGET` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_target(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(18))
    }

    /// Reads complete `UNIT_CHANNEL_OBJECT` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_channel_object(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(20))
    }

    /// Reads raw `UNIT_CHANNEL_SPELL` value.
    #[must_use]
    pub fn unit_channel_spell(&self) -> Option<i32> {
        read_i32(self.fields, field_index(22))
    }

    /// Reads raw `UNIT_BYTES_0` value.
    #[must_use]
    pub fn unit_bytes_0(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(23))
    }

    /// Reads raw `UNIT_HEALTH` value.
    #[must_use]
    pub fn unit_health(&self) -> Option<i32> {
        read_i32(self.fields, field_index(24))
    }

    /// Reads raw `UNIT_POWER1` value.
    #[must_use]
    pub fn unit_power1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(25))
    }

    /// Reads raw `UNIT_POWER2` value.
    #[must_use]
    pub fn unit_power2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(26))
    }

    /// Reads raw `UNIT_POWER3` value.
    #[must_use]
    pub fn unit_power3(&self) -> Option<i32> {
        read_i32(self.fields, field_index(27))
    }

    /// Reads raw `UNIT_POWER4` value.
    #[must_use]
    pub fn unit_power4(&self) -> Option<i32> {
        read_i32(self.fields, field_index(28))
    }

    /// Reads raw `UNIT_POWER5` value.
    #[must_use]
    pub fn unit_power5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(29))
    }

    /// Reads raw `UNIT_POWER6` value.
    #[must_use]
    pub fn unit_power6(&self) -> Option<i32> {
        read_i32(self.fields, field_index(30))
    }

    /// Reads raw `UNIT_POWER7` value.
    #[must_use]
    pub fn unit_power7(&self) -> Option<i32> {
        read_i32(self.fields, field_index(31))
    }

    /// Reads raw `UNIT_MAXHEALTH` value.
    #[must_use]
    pub fn unit_maxhealth(&self) -> Option<i32> {
        read_i32(self.fields, field_index(32))
    }

    /// Reads raw `UNIT_MAXPOWER1` value.
    #[must_use]
    pub fn unit_maxpower1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(33))
    }

    /// Reads raw `UNIT_MAXPOWER2` value.
    #[must_use]
    pub fn unit_maxpower2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(34))
    }

    /// Reads raw `UNIT_MAXPOWER3` value.
    #[must_use]
    pub fn unit_maxpower3(&self) -> Option<i32> {
        read_i32(self.fields, field_index(35))
    }

    /// Reads raw `UNIT_MAXPOWER4` value.
    #[must_use]
    pub fn unit_maxpower4(&self) -> Option<i32> {
        read_i32(self.fields, field_index(36))
    }

    /// Reads raw `UNIT_MAXPOWER5` value.
    #[must_use]
    pub fn unit_maxpower5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(37))
    }

    /// Reads raw `UNIT_MAXPOWER6` value.
    #[must_use]
    pub fn unit_maxpower6(&self) -> Option<i32> {
        read_i32(self.fields, field_index(38))
    }

    /// Reads raw `UNIT_MAXPOWER7` value.
    #[must_use]
    pub fn unit_maxpower7(&self) -> Option<i32> {
        read_i32(self.fields, field_index(39))
    }

    /// Reads `UNIT_POWER_REGEN_FLAT_MODIFIER` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_power_regen_flat_modifier(
        &self,
        index: usize,
    ) -> Result<Option<F32Bits>, UpdateFieldError> {
        let index = array_index(40, index, 7, 1, "UNIT_POWER_REGEN_FLAT_MODIFIER")?;
        Ok(read_float(self.fields, index))
    }

    /// Reads `UNIT_POWER_REGEN_INTERRUPTED_FLAT_MODIFIER` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_power_regen_interrupted_flat_modifier(
        &self,
        index: usize,
    ) -> Result<Option<F32Bits>, UpdateFieldError> {
        let index = array_index(
            47,
            index,
            7,
            1,
            "UNIT_POWER_REGEN_INTERRUPTED_FLAT_MODIFIER",
        )?;
        Ok(read_float(self.fields, index))
    }

    /// Reads raw `UNIT_LEVEL` value.
    #[must_use]
    pub fn unit_level(&self) -> Option<i32> {
        read_i32(self.fields, field_index(54))
    }

    /// Reads raw `UNIT_FACTIONTEMPLATE` value.
    #[must_use]
    pub fn unit_factiontemplate(&self) -> Option<i32> {
        read_i32(self.fields, field_index(55))
    }

    /// Reads `UNIT_VIRTUAL_ITEM_SLOT_ID` element; 3 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_virtual_item_slot_id(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(56, index, 3, 1, "UNIT_VIRTUAL_ITEM_SLOT_ID")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `UNIT_FLAGS` value.
    #[must_use]
    pub fn unit_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(59))
    }

    /// Reads raw `UNIT_FLAGS_2` value.
    #[must_use]
    pub fn unit_flags_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(60))
    }

    /// Reads raw `UNIT_AURASTATE` value.
    #[must_use]
    pub fn unit_aurastate(&self) -> Option<i32> {
        read_i32(self.fields, field_index(61))
    }

    /// Reads `UNIT_BASEATTACKTIME` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_baseattacktime(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(62, index, 2, 1, "UNIT_BASEATTACKTIME")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `UNIT_RANGEDATTACKTIME` value.
    #[must_use]
    pub fn unit_rangedattacktime(&self) -> Option<i32> {
        read_i32(self.fields, field_index(64))
    }

    /// Reads raw `UNIT_BOUNDINGRADIUS` value.
    #[must_use]
    pub fn unit_boundingradius(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(65))
    }

    /// Reads raw `UNIT_COMBATREACH` value.
    #[must_use]
    pub fn unit_combatreach(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(66))
    }

    /// Reads raw `UNIT_DISPLAYID` value.
    #[must_use]
    pub fn unit_displayid(&self) -> Option<i32> {
        read_i32(self.fields, field_index(67))
    }

    /// Reads raw `UNIT_NATIVEDISPLAYID` value.
    #[must_use]
    pub fn unit_nativedisplayid(&self) -> Option<i32> {
        read_i32(self.fields, field_index(68))
    }

    /// Reads raw `UNIT_MOUNTDISPLAYID` value.
    #[must_use]
    pub fn unit_mountdisplayid(&self) -> Option<i32> {
        read_i32(self.fields, field_index(69))
    }

    /// Reads raw `UNIT_MINDAMAGE` value.
    #[must_use]
    pub fn unit_mindamage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(70))
    }

    /// Reads raw `UNIT_MAXDAMAGE` value.
    #[must_use]
    pub fn unit_maxdamage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(71))
    }

    /// Reads raw `UNIT_MINOFFHANDDAMAGE` value.
    #[must_use]
    pub fn unit_minoffhanddamage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(72))
    }

    /// Reads raw `UNIT_MAXOFFHANDDAMAGE` value.
    #[must_use]
    pub fn unit_maxoffhanddamage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(73))
    }

    /// Reads raw `UNIT_BYTES_1` value.
    #[must_use]
    pub fn unit_bytes_1(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(74))
    }

    /// Reads raw `UNIT_PETNUMBER` value.
    #[must_use]
    pub fn unit_petnumber(&self) -> Option<i32> {
        read_i32(self.fields, field_index(75))
    }

    /// Reads raw `UNIT_PET_NAME_TIMESTAMP` value.
    #[must_use]
    pub fn unit_pet_name_timestamp(&self) -> Option<i32> {
        read_i32(self.fields, field_index(76))
    }

    /// Reads raw `UNIT_PETEXPERIENCE` value.
    #[must_use]
    pub fn unit_petexperience(&self) -> Option<i32> {
        read_i32(self.fields, field_index(77))
    }

    /// Reads raw `UNIT_PETNEXTLEVELEXP` value.
    #[must_use]
    pub fn unit_petnextlevelexp(&self) -> Option<i32> {
        read_i32(self.fields, field_index(78))
    }

    /// Reads raw `UNIT_DYNAMIC_FLAGS` value.
    #[must_use]
    pub fn unit_dynamic_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(79))
    }

    /// Reads raw `UNIT_MOD_CAST_SPEED` value.
    #[must_use]
    pub fn unit_mod_cast_speed(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(80))
    }

    /// Reads raw `UNIT_CREATED_BY_SPELL` value.
    #[must_use]
    pub fn unit_created_by_spell(&self) -> Option<i32> {
        read_i32(self.fields, field_index(81))
    }

    /// Reads raw `UNIT_NPC_FLAGS` value.
    #[must_use]
    pub fn unit_npc_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(82))
    }

    /// Reads raw `UNIT_NPC_EMOTESTATE` value.
    #[must_use]
    pub fn unit_npc_emotestate(&self) -> Option<i32> {
        read_i32(self.fields, field_index(83))
    }

    /// Reads raw `UNIT_STRENGTH` value.
    #[must_use]
    pub fn unit_strength(&self) -> Option<i32> {
        read_i32(self.fields, field_index(84))
    }

    /// Reads raw `UNIT_AGILITY` value.
    #[must_use]
    pub fn unit_agility(&self) -> Option<i32> {
        read_i32(self.fields, field_index(85))
    }

    /// Reads raw `UNIT_STAMINA` value.
    #[must_use]
    pub fn unit_stamina(&self) -> Option<i32> {
        read_i32(self.fields, field_index(86))
    }

    /// Reads raw `UNIT_INTELLECT` value.
    #[must_use]
    pub fn unit_intellect(&self) -> Option<i32> {
        read_i32(self.fields, field_index(87))
    }

    /// Reads raw `UNIT_SPIRIT` value.
    #[must_use]
    pub fn unit_spirit(&self) -> Option<i32> {
        read_i32(self.fields, field_index(88))
    }

    /// Reads raw `UNIT_POSSTAT0` value.
    #[must_use]
    pub fn unit_posstat0(&self) -> Option<i32> {
        read_i32(self.fields, field_index(89))
    }

    /// Reads raw `UNIT_POSSTAT1` value.
    #[must_use]
    pub fn unit_posstat1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(90))
    }

    /// Reads raw `UNIT_POSSTAT2` value.
    #[must_use]
    pub fn unit_posstat2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(91))
    }

    /// Reads raw `UNIT_POSSTAT3` value.
    #[must_use]
    pub fn unit_posstat3(&self) -> Option<i32> {
        read_i32(self.fields, field_index(92))
    }

    /// Reads raw `UNIT_POSSTAT4` value.
    #[must_use]
    pub fn unit_posstat4(&self) -> Option<i32> {
        read_i32(self.fields, field_index(93))
    }

    /// Reads raw `UNIT_NEGSTAT0` value.
    #[must_use]
    pub fn unit_negstat0(&self) -> Option<i32> {
        read_i32(self.fields, field_index(94))
    }

    /// Reads raw `UNIT_NEGSTAT1` value.
    #[must_use]
    pub fn unit_negstat1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(95))
    }

    /// Reads raw `UNIT_NEGSTAT2` value.
    #[must_use]
    pub fn unit_negstat2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(96))
    }

    /// Reads raw `UNIT_NEGSTAT3` value.
    #[must_use]
    pub fn unit_negstat3(&self) -> Option<i32> {
        read_i32(self.fields, field_index(97))
    }

    /// Reads raw `UNIT_NEGSTAT4` value.
    #[must_use]
    pub fn unit_negstat4(&self) -> Option<i32> {
        read_i32(self.fields, field_index(98))
    }

    /// Reads `UNIT_RESISTANCES` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_resistances(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(99, index, 7, 1, "UNIT_RESISTANCES")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `UNIT_RESISTANCEBUFFMODSPOSITIVE` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_resistancebuffmodspositive(
        &self,
        index: usize,
    ) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(106, index, 7, 1, "UNIT_RESISTANCEBUFFMODSPOSITIVE")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `UNIT_RESISTANCEBUFFMODSNEGATIVE` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_resistancebuffmodsnegative(
        &self,
        index: usize,
    ) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(113, index, 7, 1, "UNIT_RESISTANCEBUFFMODSNEGATIVE")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `UNIT_BASE_MANA` value.
    #[must_use]
    pub fn unit_base_mana(&self) -> Option<i32> {
        read_i32(self.fields, field_index(120))
    }

    /// Reads raw `UNIT_BASE_HEALTH` value.
    #[must_use]
    pub fn unit_base_health(&self) -> Option<i32> {
        read_i32(self.fields, field_index(121))
    }

    /// Reads raw `UNIT_BYTES_2` value.
    #[must_use]
    pub fn unit_bytes_2(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(122))
    }

    /// Reads raw `UNIT_ATTACK_POWER` value.
    #[must_use]
    pub fn unit_attack_power(&self) -> Option<i32> {
        read_i32(self.fields, field_index(123))
    }

    /// Reads raw `UNIT_ATTACK_POWER_MODS` value.
    #[must_use]
    pub fn unit_attack_power_mods(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(124))
    }

    /// Reads raw `UNIT_ATTACK_POWER_MULTIPLIER` value.
    #[must_use]
    pub fn unit_attack_power_multiplier(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(125))
    }

    /// Reads raw `UNIT_RANGED_ATTACK_POWER` value.
    #[must_use]
    pub fn unit_ranged_attack_power(&self) -> Option<i32> {
        read_i32(self.fields, field_index(126))
    }

    /// Reads raw `UNIT_RANGED_ATTACK_POWER_MODS` value.
    #[must_use]
    pub fn unit_ranged_attack_power_mods(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(127))
    }

    /// Reads raw `UNIT_RANGED_ATTACK_POWER_MULTIPLIER` value.
    #[must_use]
    pub fn unit_ranged_attack_power_multiplier(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(128))
    }

    /// Reads raw `UNIT_MINRANGEDDAMAGE` value.
    #[must_use]
    pub fn unit_minrangeddamage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(129))
    }

    /// Reads raw `UNIT_MAXRANGEDDAMAGE` value.
    #[must_use]
    pub fn unit_maxrangeddamage(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(130))
    }

    /// Reads `UNIT_POWER_COST_MODIFIER` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_power_cost_modifier(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(131, index, 7, 1, "UNIT_POWER_COST_MODIFIER")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `UNIT_POWER_COST_MULTIPLIER` element; 7 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn unit_power_cost_multiplier(
        &self,
        index: usize,
    ) -> Result<Option<F32Bits>, UpdateFieldError> {
        let index = array_index(138, index, 7, 1, "UNIT_POWER_COST_MULTIPLIER")?;
        Ok(read_float(self.fields, index))
    }

    /// Reads raw `UNIT_MAXHEALTHMODIFIER` value.
    #[must_use]
    pub fn unit_maxhealthmodifier(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(145))
    }

    /// Reads raw `UNIT_HOVERHEIGHT` value.
    #[must_use]
    pub fn unit_hoverheight(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(146))
    }
}
