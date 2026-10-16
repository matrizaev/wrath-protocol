use super::super::{
    UpdateFieldError, array_index, field_index, read_guid, read_i32, read_record, read_shorts,
    write_guid, write_i32, write_record, write_shorts,
};
use super::{PlayerFields, PlayerFieldsMut, VisibleItemValue, pack_shorts, unpack_shorts};
use crate::types::Guid;

impl PlayerFields<'_> {
    /// Reads raw `PLAYER_QUEST_LOG_17_5` value.
    #[must_use]
    pub fn player_quest_log_17_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(242))
    }

    /// Reads raw `PLAYER_QUEST_LOG_18_1` value.
    #[must_use]
    pub fn player_quest_log_18_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(243))
    }

    /// Reads raw `PLAYER_QUEST_LOG_18_2` value.
    #[must_use]
    pub fn player_quest_log_18_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(244))
    }

    /// Reads `PLAYER_QUEST_LOG_18_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_18_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(245, index, 2, 1, "PLAYER_QUEST_LOG_18_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_18_5` value.
    #[must_use]
    pub fn player_quest_log_18_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(247))
    }

    /// Reads raw `PLAYER_QUEST_LOG_19_1` value.
    #[must_use]
    pub fn player_quest_log_19_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(248))
    }

    /// Reads raw `PLAYER_QUEST_LOG_19_2` value.
    #[must_use]
    pub fn player_quest_log_19_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(249))
    }

    /// Reads `PLAYER_QUEST_LOG_19_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_19_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(250, index, 2, 1, "PLAYER_QUEST_LOG_19_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_19_5` value.
    #[must_use]
    pub fn player_quest_log_19_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(252))
    }

    /// Reads raw `PLAYER_QUEST_LOG_20_1` value.
    #[must_use]
    pub fn player_quest_log_20_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(253))
    }

    /// Reads raw `PLAYER_QUEST_LOG_20_2` value.
    #[must_use]
    pub fn player_quest_log_20_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(254))
    }

    /// Reads `PLAYER_QUEST_LOG_20_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_20_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(255, index, 2, 1, "PLAYER_QUEST_LOG_20_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_20_5` value.
    #[must_use]
    pub fn player_quest_log_20_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(257))
    }

    /// Reads raw `PLAYER_QUEST_LOG_21_1` value.
    #[must_use]
    pub fn player_quest_log_21_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(258))
    }

    /// Reads raw `PLAYER_QUEST_LOG_21_2` value.
    #[must_use]
    pub fn player_quest_log_21_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(259))
    }

    /// Reads `PLAYER_QUEST_LOG_21_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_21_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(260, index, 2, 1, "PLAYER_QUEST_LOG_21_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_21_5` value.
    #[must_use]
    pub fn player_quest_log_21_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(262))
    }

    /// Reads raw `PLAYER_QUEST_LOG_22_1` value.
    #[must_use]
    pub fn player_quest_log_22_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(263))
    }

    /// Reads raw `PLAYER_QUEST_LOG_22_2` value.
    #[must_use]
    pub fn player_quest_log_22_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(264))
    }

    /// Reads `PLAYER_QUEST_LOG_22_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_22_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(265, index, 2, 1, "PLAYER_QUEST_LOG_22_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_22_5` value.
    #[must_use]
    pub fn player_quest_log_22_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(267))
    }

    /// Reads raw `PLAYER_QUEST_LOG_23_1` value.
    #[must_use]
    pub fn player_quest_log_23_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(268))
    }

    /// Reads raw `PLAYER_QUEST_LOG_23_2` value.
    #[must_use]
    pub fn player_quest_log_23_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(269))
    }

    /// Reads `PLAYER_QUEST_LOG_23_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_23_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(270, index, 2, 1, "PLAYER_QUEST_LOG_23_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_23_5` value.
    #[must_use]
    pub fn player_quest_log_23_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(272))
    }

    /// Reads raw `PLAYER_QUEST_LOG_24_1` value.
    #[must_use]
    pub fn player_quest_log_24_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(273))
    }

    /// Reads raw `PLAYER_QUEST_LOG_24_2` value.
    #[must_use]
    pub fn player_quest_log_24_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(274))
    }

    /// Reads `PLAYER_QUEST_LOG_24_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_24_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(275, index, 2, 1, "PLAYER_QUEST_LOG_24_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_24_5` value.
    #[must_use]
    pub fn player_quest_log_24_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(277))
    }

    /// Reads raw `PLAYER_QUEST_LOG_25_1` value.
    #[must_use]
    pub fn player_quest_log_25_1(&self) -> Option<i32> {
        read_i32(self.fields, field_index(278))
    }

    /// Reads raw `PLAYER_QUEST_LOG_25_2` value.
    #[must_use]
    pub fn player_quest_log_25_2(&self) -> Option<i32> {
        read_i32(self.fields, field_index(279))
    }

    /// Reads `PLAYER_QUEST_LOG_25_3` element; 2 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_quest_log_25_3(
        &self,
        index: usize,
    ) -> Result<Option<[u16; 2]>, UpdateFieldError> {
        let index = array_index(280, index, 2, 1, "PLAYER_QUEST_LOG_25_3")?;
        Ok(read_shorts(self.fields, index))
    }

    /// Reads raw `PLAYER_QUEST_LOG_25_5` value.
    #[must_use]
    pub fn player_quest_log_25_5(&self) -> Option<i32> {
        read_i32(self.fields, field_index(282))
    }

    /// Reads one `PLAYER_VISIBLE_ITEM` record; 19 two-word elements.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_visible_item(
        &self,
        index: usize,
    ) -> Result<Option<VisibleItemValue>, UpdateFieldError> {
        let index = array_index(283, index, 19, 2, "PLAYER_VISIBLE_ITEM")?;
        let Some([entry_id, enchantments]) = read_record::<2>(self.fields, index)? else {
            return Ok(None);
        };
        Ok(Some(VisibleItemValue {
            entry_id,
            enchantments: unpack_shorts(enchantments),
        }))
    }

    /// Reads raw `PLAYER_CHOSEN_TITLE` value.
    #[must_use]
    pub fn player_chosen_title(&self) -> Option<i32> {
        read_i32(self.fields, field_index(321))
    }

    /// Reads raw `PLAYER_FAKE_INEBRIATION` value.
    #[must_use]
    pub fn player_fake_inebriation(&self) -> Option<i32> {
        read_i32(self.fields, field_index(322))
    }

    /// Reads `PLAYER_FIELD_INV` element; 150 two-word elements.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_field_inv(&self, index: usize) -> Result<Option<Guid>, UpdateFieldError> {
        let index = array_index(324, index, 150, 2, "PLAYER_FIELD_INV")?;
        read_guid(self.fields, index)
    }

    /// Reads complete `PLAYER_FARSIGHT` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn player_farsight(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(624))
    }
}

impl PlayerFieldsMut<'_> {
    /// Sets raw `PLAYER_QUEST_LOG_17_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_17_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(242), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_18_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_18_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(243), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_18_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_18_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(244), value)
    }

    /// Sets `PLAYER_QUEST_LOG_18_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_18_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(245, index, 2, 1, "PLAYER_QUEST_LOG_18_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_18_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_18_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(247), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_19_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_19_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(248), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_19_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_19_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(249), value)
    }

    /// Sets `PLAYER_QUEST_LOG_19_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_19_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(250, index, 2, 1, "PLAYER_QUEST_LOG_19_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_19_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_19_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(252), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_20_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_20_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(253), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_20_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_20_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(254), value)
    }

    /// Sets `PLAYER_QUEST_LOG_20_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_20_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(255, index, 2, 1, "PLAYER_QUEST_LOG_20_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_20_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_20_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(257), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_21_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_21_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(258), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_21_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_21_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(259), value)
    }

    /// Sets `PLAYER_QUEST_LOG_21_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_21_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(260, index, 2, 1, "PLAYER_QUEST_LOG_21_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_21_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_21_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(262), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_22_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_22_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(263), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_22_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_22_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(264), value)
    }

    /// Sets `PLAYER_QUEST_LOG_22_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_22_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(265, index, 2, 1, "PLAYER_QUEST_LOG_22_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_22_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_22_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(267), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_23_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_23_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(268), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_23_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_23_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(269), value)
    }

    /// Sets `PLAYER_QUEST_LOG_23_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_23_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(270, index, 2, 1, "PLAYER_QUEST_LOG_23_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_23_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_23_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(272), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_24_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_24_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(273), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_24_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_24_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(274), value)
    }

    /// Sets `PLAYER_QUEST_LOG_24_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_24_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(275, index, 2, 1, "PLAYER_QUEST_LOG_24_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_24_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_24_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(277), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_25_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_25_1(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(278), value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_25_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_25_2(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(279), value)
    }

    /// Sets `PLAYER_QUEST_LOG_25_3` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_25_3(
        &mut self,
        index: usize,
        value: [u16; 2],
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(280, index, 2, 1, "PLAYER_QUEST_LOG_25_3")?;
        write_shorts(self.fields, index, value)
    }

    /// Sets raw `PLAYER_QUEST_LOG_25_5` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_quest_log_25_5(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(282), value)
    }

    /// Sets one `PLAYER_VISIBLE_ITEM` record transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_visible_item(
        &mut self,
        index: usize,
        value: VisibleItemValue,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(283, index, 19, 2, "PLAYER_VISIBLE_ITEM")?;
        let [first, second] = value.enchantments;
        write_record(
            self.fields,
            index,
            [value.entry_id, pack_shorts(first, second)],
        )
    }

    /// Sets raw `PLAYER_CHOSEN_TITLE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_chosen_title(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(321), value)
    }

    /// Sets raw `PLAYER_FAKE_INEBRIATION` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_fake_inebriation(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(322), value)
    }

    /// Sets `PLAYER_FIELD_INV` element transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_field_inv(
        &mut self,
        index: usize,
        value: Guid,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(324, index, 150, 2, "PLAYER_FIELD_INV")?;
        write_guid(self.fields, index, value)
    }

    /// Sets complete `PLAYER_FARSIGHT` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_player_farsight(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(624), value)
    }
}
