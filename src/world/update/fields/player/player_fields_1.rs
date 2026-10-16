use super::super::{
    UpdateFieldError, array_index, field_index, read_i32, read_shorts, write_i32, write_shorts,
};
use super::{PlayerFields, PlayerFieldsMut};

impl PlayerFields<'_> {
    /// Reads raw `PLAYER_QUEST_LOG_8_2` value.
    #[must_use]
    pub fn player_quest_log_8_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(194))
    }

    /// Reads `PLAYER_QUEST_LOG_8_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_8_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(195, index, 2, 1, "PLAYER_QUEST_LOG_8_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_8_5` value.
    #[must_use]
    pub fn player_quest_log_8_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(197))
    }

    /// Reads raw `PLAYER_QUEST_LOG_9_1` value.
    #[must_use]
    pub fn player_quest_log_9_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(198))
    }

    /// Reads raw `PLAYER_QUEST_LOG_9_2` value.
    #[must_use]
    pub fn player_quest_log_9_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(199))
    }

    /// Reads `PLAYER_QUEST_LOG_9_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_9_3(&self, index: usize) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(200, index, 2, 1, "PLAYER_QUEST_LOG_9_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_9_5` value.
    #[must_use]
    pub fn player_quest_log_9_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(202))
    }

    /// Reads raw `PLAYER_QUEST_LOG_10_1` value.
    #[must_use]
    pub fn player_quest_log_10_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(203))
    }

    /// Reads raw `PLAYER_QUEST_LOG_10_2` value.
    #[must_use]
    pub fn player_quest_log_10_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(204))
    }

    /// Reads `PLAYER_QUEST_LOG_10_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_10_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(205, index, 2, 1, "PLAYER_QUEST_LOG_10_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_10_5` value.
    #[must_use]
    pub fn player_quest_log_10_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(207))
    }

    /// Reads raw `PLAYER_QUEST_LOG_11_1` value.
    #[must_use]
    pub fn player_quest_log_11_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(208))
    }

    /// Reads raw `PLAYER_QUEST_LOG_11_2` value.
    #[must_use]
    pub fn player_quest_log_11_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(209))
    }

    /// Reads `PLAYER_QUEST_LOG_11_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_11_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(210, index, 2, 1, "PLAYER_QUEST_LOG_11_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_11_5` value.
    #[must_use]
    pub fn player_quest_log_11_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(212))
    }

    /// Reads raw `PLAYER_QUEST_LOG_12_1` value.
    #[must_use]
    pub fn player_quest_log_12_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(213))
    }

    /// Reads raw `PLAYER_QUEST_LOG_12_2` value.
    #[must_use]
    pub fn player_quest_log_12_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(214))
    }

    /// Reads `PLAYER_QUEST_LOG_12_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_12_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(215, index, 2, 1, "PLAYER_QUEST_LOG_12_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_12_5` value.
    #[must_use]
    pub fn player_quest_log_12_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(217))
    }

    /// Reads raw `PLAYER_QUEST_LOG_13_1` value.
    #[must_use]
    pub fn player_quest_log_13_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(218))
    }

    /// Reads raw `PLAYER_QUEST_LOG_13_2` value.
    #[must_use]
    pub fn player_quest_log_13_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(219))
    }

    /// Reads `PLAYER_QUEST_LOG_13_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_13_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(220, index, 2, 1, "PLAYER_QUEST_LOG_13_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_13_5` value.
    #[must_use]
    pub fn player_quest_log_13_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(222))
    }

    /// Reads raw `PLAYER_QUEST_LOG_14_1` value.
    #[must_use]
    pub fn player_quest_log_14_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(223))
    }

    /// Reads raw `PLAYER_QUEST_LOG_14_2` value.
    #[must_use]
    pub fn player_quest_log_14_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(224))
    }

    /// Reads `PLAYER_QUEST_LOG_14_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_14_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(225, index, 2, 1, "PLAYER_QUEST_LOG_14_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_14_5` value.
    #[must_use]
    pub fn player_quest_log_14_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(227))
    }

    /// Reads raw `PLAYER_QUEST_LOG_15_1` value.
    #[must_use]
    pub fn player_quest_log_15_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(228))
    }

    /// Reads raw `PLAYER_QUEST_LOG_15_2` value.
    #[must_use]
    pub fn player_quest_log_15_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(229))
    }

    /// Reads `PLAYER_QUEST_LOG_15_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_15_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(230, index, 2, 1, "PLAYER_QUEST_LOG_15_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_15_5` value.
    #[must_use]
    pub fn player_quest_log_15_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(232))
    }

    /// Reads raw `PLAYER_QUEST_LOG_16_1` value.
    #[must_use]
    pub fn player_quest_log_16_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(233))
    }

    /// Reads raw `PLAYER_QUEST_LOG_16_2` value.
    #[must_use]
    pub fn player_quest_log_16_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(234))
    }

    /// Reads `PLAYER_QUEST_LOG_16_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_16_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(235, index, 2, 1, "PLAYER_QUEST_LOG_16_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_16_5` value.
    #[must_use]
    pub fn player_quest_log_16_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(237))
    }

    /// Reads raw `PLAYER_QUEST_LOG_17_1` value.
    #[must_use]
    pub fn player_quest_log_17_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(238))
    }

    /// Reads raw `PLAYER_QUEST_LOG_17_2` value.
    #[must_use]
    pub fn player_quest_log_17_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(239))
    }

    /// Reads `PLAYER_QUEST_LOG_17_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_17_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(240, index, 2, 1, "PLAYER_QUEST_LOG_17_3")?;
        Ok(read_shorts(self.fields, index))
    }
}

impl PlayerFieldsMut<'_> {
    /// Sets raw `PLAYER_QUEST_LOG_8_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_8_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(194), value)
    }

    /// Sets `PLAYER_QUEST_LOG_8_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_8_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(195, index, 2, 1, "PLAYER_QUEST_LOG_8_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_8_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_8_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(197), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_9_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_9_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(198), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_9_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_9_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(199), value)
    }

    /// Sets `PLAYER_QUEST_LOG_9_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_9_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(200, index, 2, 1, "PLAYER_QUEST_LOG_9_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_9_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_9_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(202), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_10_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_10_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(203), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_10_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_10_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(204), value)
    }

    /// Sets `PLAYER_QUEST_LOG_10_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_10_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(205, index, 2, 1, "PLAYER_QUEST_LOG_10_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_10_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_10_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(207), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_11_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_11_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(208), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_11_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_11_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(209), value)
    }

    /// Sets `PLAYER_QUEST_LOG_11_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_11_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(210, index, 2, 1, "PLAYER_QUEST_LOG_11_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_11_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_11_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(212), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_12_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_12_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(213), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_12_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_12_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(214), value)
    }

    /// Sets `PLAYER_QUEST_LOG_12_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_12_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(215, index, 2, 1, "PLAYER_QUEST_LOG_12_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_12_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_12_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(217), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_13_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_13_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(218), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_13_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_13_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(219), value)
    }

    /// Sets `PLAYER_QUEST_LOG_13_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_13_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(220, index, 2, 1, "PLAYER_QUEST_LOG_13_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_13_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_13_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(222), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_14_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_14_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(223), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_14_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_14_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(224), value)
    }

    /// Sets `PLAYER_QUEST_LOG_14_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_14_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(225, index, 2, 1, "PLAYER_QUEST_LOG_14_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_14_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_14_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(227), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_15_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_15_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(228), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_15_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_15_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(229), value)
    }

    /// Sets `PLAYER_QUEST_LOG_15_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_15_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(230, index, 2, 1, "PLAYER_QUEST_LOG_15_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_15_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_15_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(232), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_16_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_16_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(233), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_16_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_16_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(234), value)
    }

    /// Sets `PLAYER_QUEST_LOG_16_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_16_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(235, index, 2, 1, "PLAYER_QUEST_LOG_16_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_16_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_16_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(237), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_17_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_17_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(238), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_17_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_17_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(239), value)
    }

    /// Sets `PLAYER_QUEST_LOG_17_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_17_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(240, index, 2, 1, "PLAYER_QUEST_LOG_17_3")?;
        write_shorts(self.fields, index, value)
    }
}
