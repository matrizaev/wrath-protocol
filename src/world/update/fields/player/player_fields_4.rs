use super::super::{
    UpdateFieldError, array_index, field_index, read_bytes, read_float, read_i32, read_shorts,
    write_bytes, write_float, write_i32, write_shorts,
};
use super::{PlayerFields, PlayerFieldsMut};
use crate::types::F32Bits;

impl PlayerFields<'_> {
    /// Reads `PLAYER_BUYBACK_TIMESTAMP` element; 12 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_buyback_timestamp(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1213, index, 12, 1, "PLAYER_BUYBACK_TIMESTAMP")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `PLAYER_KILLS` value.
    #[must_use]
    pub fn player_kills(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(1225))
    }

    /// Reads raw `PLAYER_TODAY_CONTRIBUTION` value.
    #[must_use]
    pub fn player_today_contribution(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1226))
    }

    /// Reads raw `PLAYER_YESTERDAY_CONTRIBUTION` value.
    #[must_use]
    pub fn player_yesterday_contribution(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1227))
    }

    /// Reads raw `PLAYER_LIFETIME_HONORABLE_KILLS` value.
    #[must_use]
    pub fn player_lifetime_honorable_kills(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1228))
    }

    /// Reads `PLAYER_FIELD_BYTES2` as its four lossless little-endian bytes.
    #[must_use]
    pub fn player_field_bytes2(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(1229))
    }

    /// Reads raw `PLAYER_WATCHED_FACTION_INDEX` value.
    #[must_use]
    pub fn player_watched_faction_index(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1230))
    }

    /// Reads `PLAYER_COMBAT_RATING_1` element; 25 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_combat_rating_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1231, index, 25, 1, "PLAYER_COMBAT_RATING_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `PLAYER_ARENA_TEAM_INFO_1_1` element; 21 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_arena_team_info_1_1(
        &self,
        index: usize,
    ) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1256, index, 21, 1, "PLAYER_ARENA_TEAM_INFO_1_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `PLAYER_HONOR_CURRENCY` value.
    #[must_use]
    pub fn player_honor_currency(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1277))
    }

    /// Reads raw `PLAYER_ARENA_CURRENCY` value.
    #[must_use]
    pub fn player_arena_currency(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1278))
    }

    /// Reads raw `PLAYER_MAX_LEVEL` value.
    #[must_use]
    pub fn player_max_level(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1279))
    }

    /// Reads `PLAYER_DAILY_QUESTS_1` element; 25 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_daily_quests_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1280, index, 25, 1, "PLAYER_DAILY_QUESTS_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `PLAYER_RUNE_REGEN_1` element; 4 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_rune_regen_1(&self, index: usize) -> Result<Option<F32Bits>, UpdateFieldError> {
        let index = array_index(1305, index, 4, 1, "PLAYER_RUNE_REGEN_1")?;
        Ok(read_float(self.fields, index))
    }

    /// Reads `PLAYER_NO_REAGENT_COST_1` element; 3 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_no_reagent_cost_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1309, index, 3, 1, "PLAYER_NO_REAGENT_COST_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `PLAYER_GLYPH_SLOTS_1` element; 6 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_glyph_slots_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1312, index, 6, 1, "PLAYER_GLYPH_SLOTS_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads `PLAYER_GLYPHS_1` element; 6 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_glyphs_1(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(1318, index, 6, 1, "PLAYER_GLYPHS_1")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `PLAYER_GLYPHS_ENABLED` value.
    #[must_use]
    pub fn player_glyphs_enabled(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1324))
    }

    /// Reads raw `PLAYER_PET_SPELL_POWER` value.
    #[must_use]
    pub fn player_pet_spell_power(&self) -> Option<i32> {
        read_i32(self.fields, field_index(1325))
    }
}

impl PlayerFieldsMut<'_> {
    /// Sets `PLAYER_BUYBACK_TIMESTAMP` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_buyback_timestamp(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1213, index, 12, 1, "PLAYER_BUYBACK_TIMESTAMP")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `PLAYER_KILLS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_kills(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(1225), value)
    }

    /// Sets raw `PLAYER_TODAY_CONTRIBUTION` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_today_contribution(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1226), value)
    }

    /// Sets raw `PLAYER_YESTERDAY_CONTRIBUTION` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_yesterday_contribution(
        &mut self,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1227), value)
    }

    /// Sets raw `PLAYER_LIFETIME_HONORABLE_KILLS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_lifetime_honorable_kills(
        &mut self,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1228), value)
    }

    /// Sets all four `PLAYER_FIELD_BYTES2` bytes without interpreting them.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_field_bytes2(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(1229), value)
    }

    /// Sets raw `PLAYER_WATCHED_FACTION_INDEX` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_watched_faction_index(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1230), value)
    }

    /// Sets `PLAYER_COMBAT_RATING_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_combat_rating_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1231, index, 25, 1, "PLAYER_COMBAT_RATING_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `PLAYER_ARENA_TEAM_INFO_1_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_arena_team_info_1_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1256, index, 21, 1, "PLAYER_ARENA_TEAM_INFO_1_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `PLAYER_HONOR_CURRENCY` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_honor_currency(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1277), value)
    }

    /// Sets raw `PLAYER_ARENA_CURRENCY` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_arena_currency(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1278), value)
    }

    /// Sets raw `PLAYER_MAX_LEVEL` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_max_level(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1279), value)
    }

    /// Sets `PLAYER_DAILY_QUESTS_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_daily_quests_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1280, index, 25, 1, "PLAYER_DAILY_QUESTS_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `PLAYER_RUNE_REGEN_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_rune_regen_1(
        &mut self,
        index: usize,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1305, index, 4, 1, "PLAYER_RUNE_REGEN_1")?;
        write_float(self.fields, index, value)
    }

    /// Sets `PLAYER_NO_REAGENT_COST_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_no_reagent_cost_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1309, index, 3, 1, "PLAYER_NO_REAGENT_COST_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `PLAYER_GLYPH_SLOTS_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_glyph_slots_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1312, index, 6, 1, "PLAYER_GLYPH_SLOTS_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets `PLAYER_GLYPHS_1` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_glyphs_1(
        &mut self,
        index: usize,
        value: i32,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(1318, index, 6, 1, "PLAYER_GLYPHS_1")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `PLAYER_GLYPHS_ENABLED` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_glyphs_enabled(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1324), value)
    }

    /// Sets raw `PLAYER_PET_SPELL_POWER` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_pet_spell_power(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(1325), value)
    }
}
