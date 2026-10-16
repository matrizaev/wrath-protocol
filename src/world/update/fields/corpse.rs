use super::{
    ObjectFields, ObjectFieldsMut, UpdateFieldError, UpdateFields, array_index, field_index,
    read_bytes, read_guid, read_i32, write_bytes, write_guid, write_i32,
};
use crate::types::Guid;

/// Immutable corpse update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct CorpseFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> CorpseFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Returns inherited object fields using absolute native indices.
    pub fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }

    /// Reads complete `CORPSE_OWNER` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn corpse_owner(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(6))
    }

    /// Reads complete `CORPSE_PARTY` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn corpse_party(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(8))
    }

    /// Reads raw `CORPSE_DISPLAY_ID` value.
    #[must_use]
    pub fn corpse_display_id(&self) -> Option<i32> {
        read_i32(self.fields, field_index(10))
    }

    /// Reads `CORPSE_ITEM` element; 19 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn corpse_item(&self, index: usize) -> Result<Option<i32>, UpdateFieldError> {
        let index = array_index(11, index, 19, 1, "CORPSE_ITEM")?;
        Ok(read_i32(self.fields, index))
    }

    /// Reads raw `CORPSE_BYTES_1` value.
    #[must_use]
    pub fn corpse_bytes_1(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(30))
    }

    /// Reads raw `CORPSE_BYTES_2` value.
    #[must_use]
    pub fn corpse_bytes_2(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(31))
    }

    /// Reads raw `CORPSE_GUILD` value.
    #[must_use]
    pub fn corpse_guild(&self) -> Option<i32> {
        read_i32(self.fields, field_index(32))
    }

    /// Reads raw `CORPSE_FLAGS` value.
    #[must_use]
    pub fn corpse_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(33))
    }

    /// Reads raw `CORPSE_DYNAMIC_FLAGS` value.
    #[must_use]
    pub fn corpse_dynamic_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(34))
    }
}

/// Mutable corpse update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct CorpseFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> CorpseFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> CorpseFields<'_> {
        CorpseFields::new(self.fields)
    }

    /// Returns mutable inherited object fields using absolute native indices.
    pub fn object_fields(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self.fields)
    }

    /// Sets complete `CORPSE_OWNER` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_owner(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(6), value)
    }

    /// Sets complete `CORPSE_PARTY` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_party(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(8), value)
    }

    /// Sets raw `CORPSE_DISPLAY_ID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_display_id(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(10), value)
    }

    /// Sets `CORPSE_ITEM` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_item(&mut self, index: usize, value: i32) -> Result<(), UpdateFieldError> {
        let index = array_index(11, index, 19, 1, "CORPSE_ITEM")?;
        write_i32(self.fields, index, value)
    }

    /// Sets raw `CORPSE_BYTES_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_bytes_1(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(30), value)
    }

    /// Sets raw `CORPSE_BYTES_2` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_bytes_2(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(31), value)
    }

    /// Sets raw `CORPSE_GUILD` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_guild(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(32), value)
    }

    /// Sets raw `CORPSE_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(33), value)
    }

    /// Sets raw `CORPSE_DYNAMIC_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_corpse_dynamic_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(34), value)
    }
}

impl UpdateFields {
    /// Borrows immutable corpse field accessors.
    pub const fn corpse_fields(&self) -> CorpseFields<'_> {
        CorpseFields::new(self)
    }

    /// Borrows mutable corpse field accessors.
    pub fn corpse_fields_mut(&mut self) -> CorpseFieldsMut<'_> {
        CorpseFieldsMut::new(self)
    }
}
