use super::super::{
    UpdateFieldError, array_index, field_index, read_bytes, read_guid, read_i32, read_shorts,
    write_bytes, write_guid, write_i32, write_shorts,
};
use super::{PlayerFields, PlayerFieldsMut};
use crate::types::Guid;

impl PlayerFields<'_> {
    /// Reads complete `PLAYER_DUEL_ARBITER` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_duel_arbiter(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(148))
    }

    /// Reads raw `PLAYER_FLAGS` value.
    #[must_use]
    pub fn player_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(150))
    }

    /// Reads raw `PLAYER_GUILDID` value.
    #[must_use]
    pub fn player_guildid(&self) -> Option<i32> {
        read_i32(self.fields, field_index(151))
    }

    /// Reads raw `PLAYER_GUILDRANK` value.
    #[must_use]
    pub fn player_guildrank(&self) -> Option<i32> {
        read_i32(self.fields, field_index(152))
    }

    /// Reads raw `PLAYER_FIELD_BYTES` value.
    #[must_use]
    pub fn player_field_bytes(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(153))
    }

    /// Reads raw `PLAYER_BYTES_2` value.
    #[must_use]
    pub fn player_bytes_2(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(154))
    }

    /// Reads raw `PLAYER_BYTES_3` value.
    #[must_use]
    pub fn player_bytes_3(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(155))
    }

    /// Reads raw `PLAYER_DUEL_TEAM` value.
    #[must_use]
    pub fn player_duel_team(&self) -> Option<i32> {
        read_i32(self.fields, field_index(156))
    }

    /// Reads raw `PLAYER_GUILD_TIMESTAMP` value.
    #[must_use]
    pub fn player_guild_timestamp(&self) -> Option<i32> {
        read_i32(self.fields, field_index(157))
    }

    /// Reads raw `PLAYER_QUEST_LOG_1_1` value.
    #[must_use]
    pub fn player_quest_log_1_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(158))
    }

    /// Reads raw `PLAYER_QUEST_LOG_1_2` value.
    #[must_use]
    pub fn player_quest_log_1_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(159))
    }

    /// Reads `PLAYER_QUEST_LOG_1_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_1_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(160, index, 2, 1, "PLAYER_QUEST_LOG_1_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_1_4` value.
    #[must_use]
    pub fn player_quest_log_1_4(&self) -> Option<i32> {
        read_i32(self.fields, field_index(162))
    }

    /// Reads raw `PLAYER_QUEST_LOG_2_1` value.
    #[must_use]
    pub fn player_quest_log_2_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(163))
    }

    /// Reads raw `PLAYER_QUEST_LOG_2_2` value.
    #[must_use]
    pub fn player_quest_log_2_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(164))
    }

    /// Reads `PLAYER_QUEST_LOG_2_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_2_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(165, index, 2, 1, "PLAYER_QUEST_LOG_2_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_2_5` value.
    #[must_use]
    pub fn player_quest_log_2_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(167))
    }

    /// Reads raw `PLAYER_QUEST_LOG_3_1` value.
    #[must_use]
    pub fn player_quest_log_3_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(168))
    }

    /// Reads raw `PLAYER_QUEST_LOG_3_2` value.
    #[must_use]
    pub fn player_quest_log_3_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(169))
    }

    /// Reads `PLAYER_QUEST_LOG_3_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_3_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(170, index, 2, 1, "PLAYER_QUEST_LOG_3_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_3_5` value.
    #[must_use]
    pub fn player_quest_log_3_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(172))
    }

    /// Reads raw `PLAYER_QUEST_LOG_4_1` value.
    #[must_use]
    pub fn player_quest_log_4_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(173))
    }

    /// Reads raw `PLAYER_QUEST_LOG_4_2` value.
    #[must_use]
    pub fn player_quest_log_4_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(174))
    }

    /// Reads `PLAYER_QUEST_LOG_4_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_4_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(175, index, 2, 1, "PLAYER_QUEST_LOG_4_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_4_5` value.
    #[must_use]
    pub fn player_quest_log_4_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(177))
    }

    /// Reads raw `PLAYER_QUEST_LOG_5_1` value.
    #[must_use]
    pub fn player_quest_log_5_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(178))
    }

    /// Reads raw `PLAYER_QUEST_LOG_5_2` value.
    #[must_use]
    pub fn player_quest_log_5_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(179))
    }

    /// Reads `PLAYER_QUEST_LOG_5_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_5_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(180, index, 2, 1, "PLAYER_QUEST_LOG_5_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_5_5` value.
    #[must_use]
    pub fn player_quest_log_5_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(182))
    }

    /// Reads raw `PLAYER_QUEST_LOG_6_1` value.
    #[must_use]
    pub fn player_quest_log_6_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(183))
    }

    /// Reads raw `PLAYER_QUEST_LOG_6_2` value.
    #[must_use]
    pub fn player_quest_log_6_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(184))
    }

    /// Reads `PLAYER_QUEST_LOG_6_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_6_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(185, index, 2, 1, "PLAYER_QUEST_LOG_6_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_6_5` value.
    #[must_use]
    pub fn player_quest_log_6_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(187))
    }

    /// Reads raw `PLAYER_QUEST_LOG_7_1` value.
    #[must_use]
    pub fn player_quest_log_7_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(188))
    }

    /// Reads raw `PLAYER_QUEST_LOG_7_2` value.
    #[must_use]
    pub fn player_quest_log_7_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(189))
    }

    /// Reads `PLAYER_QUEST_LOG_7_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_7_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(190, index, 2, 1, "PLAYER_QUEST_LOG_7_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_7_5` value.
    #[must_use]
    pub fn player_quest_log_7_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(192))
    }

    /// Reads raw `PLAYER_QUEST_LOG_8_1` value.
    #[must_use]
    pub fn player_quest_log_8_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(193))
    }
}

impl PlayerFieldsMut<'_> {
    /// Sets complete `PLAYER_DUEL_ARBITER` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_duel_arbiter(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(148), value)
    }

    /// Sets raw `PLAYER_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(150), value)
    }

    /// Sets raw `PLAYER_GUILDID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_guildid(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(151), value)
    }

    /// Sets raw `PLAYER_GUILDRANK` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_guildrank(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(152), value)
    }

    /// Sets raw `PLAYER_FIELD_BYTES` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_field_bytes(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(153), value)
    }

    /// Sets raw `PLAYER_BYTES_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_bytes_2(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(154), value)
    }

    /// Sets raw `PLAYER_BYTES_3` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_bytes_3(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(155), value)
    }

    /// Sets raw `PLAYER_DUEL_TEAM` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_duel_team(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(156), value)
    }

    /// Sets raw `PLAYER_GUILD_TIMESTAMP` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_guild_timestamp(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(157), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_1_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_1_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(158), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_1_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_1_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(159), value)
    }

    /// Sets `PLAYER_QUEST_LOG_1_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_1_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(160, index, 2, 1, "PLAYER_QUEST_LOG_1_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_1_4` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_1_4(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(162), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_2_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_2_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(163), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_2_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_2_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(164), value)
    }

    /// Sets `PLAYER_QUEST_LOG_2_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_2_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(165, index, 2, 1, "PLAYER_QUEST_LOG_2_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_2_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_2_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(167), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_3_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_3_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(168), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_3_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_3_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(169), value)
    }

    /// Sets `PLAYER_QUEST_LOG_3_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_3_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(170, index, 2, 1, "PLAYER_QUEST_LOG_3_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_3_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_3_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(172), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_4_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_4_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(173), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_4_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_4_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(174), value)
    }

    /// Sets `PLAYER_QUEST_LOG_4_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_4_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(175, index, 2, 1, "PLAYER_QUEST_LOG_4_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_4_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_4_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(177), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_5_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_5_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(178), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_5_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_5_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(179), value)
    }

    /// Sets `PLAYER_QUEST_LOG_5_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_5_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(180, index, 2, 1, "PLAYER_QUEST_LOG_5_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_5_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_5_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(182), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_6_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_6_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(183), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_6_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_6_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(184), value)
    }

    /// Sets `PLAYER_QUEST_LOG_6_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_6_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(185, index, 2, 1, "PLAYER_QUEST_LOG_6_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_6_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_6_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(187), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_7_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_7_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(188), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_7_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_7_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(189), value)
    }

    /// Sets `PLAYER_QUEST_LOG_7_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_7_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(190, index, 2, 1, "PLAYER_QUEST_LOG_7_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_7_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_7_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(192), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_8_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_8_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(193), value)
    }
}
