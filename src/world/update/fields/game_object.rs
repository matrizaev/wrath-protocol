use super::{
    ObjectFields, ObjectFieldsMut, UpdateFieldError, UpdateFields, array_index, field_index,
    read_bytes, read_float, read_guid, read_i32, read_shorts, write_bytes, write_float, write_guid,
    write_i32, write_shorts,
};
use crate::types::{F32Bits, Guid};

/// Immutable gameobject update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct GameObjectFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> GameObjectFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Returns inherited object fields using absolute native indices.
    pub fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }

    /// Reads complete `GAMEOBJECT_CREATED_BY` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn gameobject_created_by(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(6))
    }

    /// Reads raw `GAMEOBJECT_DISPLAYID` value.
    #[must_use]
    pub fn gameobject_displayid(&self) -> Option<i32> {
        read_i32(self.fields, field_index(8))
    }

    /// Reads raw `GAMEOBJECT_FLAGS` value.
    #[must_use]
    pub fn gameobject_flags(&self) -> Option<i32> {
        read_i32(self.fields, field_index(9))
    }

    /// Reads `GAMEOBJECT_PARENTROTATION` element; 4 words.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn gameobject_parentrotation(
        &self,
        index: usize,
    ) -> Result<Option<F32Bits>, UpdateFieldError> {
        let index = array_index(10, index, 4, 1, "GAMEOBJECT_PARENTROTATION")?;
        Ok(read_float(self.fields, index))
    }

    /// Reads raw `GAMEOBJECT_DYNAMIC` value.
    #[must_use]
    pub fn gameobject_dynamic(&self) -> Option<[u16; 2]> {
        read_shorts(self.fields, field_index(14))
    }

    /// Reads raw `GAMEOBJECT_FACTION` value.
    #[must_use]
    pub fn gameobject_faction(&self) -> Option<i32> {
        read_i32(self.fields, field_index(15))
    }

    /// Reads raw `GAMEOBJECT_LEVEL` value.
    #[must_use]
    pub fn gameobject_level(&self) -> Option<i32> {
        read_i32(self.fields, field_index(16))
    }

    /// Reads raw `GAMEOBJECT_BYTES_1` value.
    #[must_use]
    pub fn gameobject_bytes_1(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(17))
    }
}

/// Mutable gameobject update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct GameObjectFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> GameObjectFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> GameObjectFields<'_> {
        GameObjectFields::new(self.fields)
    }

    /// Returns mutable inherited object fields using absolute native indices.
    pub fn object_fields(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self.fields)
    }

    /// Sets complete `GAMEOBJECT_CREATED_BY` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_created_by(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(6), value)
    }

    /// Sets raw `GAMEOBJECT_DISPLAYID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_displayid(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(8), value)
    }

    /// Sets raw `GAMEOBJECT_FLAGS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_flags(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(9), value)
    }

    /// Sets `GAMEOBJECT_PARENTROTATION` element.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_parentrotation(
        &mut self,
        index: usize,
        value: F32Bits,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(10, index, 4, 1, "GAMEOBJECT_PARENTROTATION")?;
        write_float(self.fields, index, value)
    }

    /// Sets raw `GAMEOBJECT_DYNAMIC` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_dynamic(&mut self, value: [u16; 2]) -> Result<(), UpdateFieldError> {
        write_shorts(self.fields, field_index(14), value)
    }

    /// Sets raw `GAMEOBJECT_FACTION` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_faction(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(15), value)
    }

    /// Sets raw `GAMEOBJECT_LEVEL` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_level(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(16), value)
    }

    /// Sets raw `GAMEOBJECT_BYTES_1` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_gameobject_bytes_1(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(17), value)
    }
}

impl UpdateFields {
    /// Borrows immutable gameobject field accessors.
    pub const fn game_object_fields(&self) -> GameObjectFields<'_> {
        GameObjectFields::new(self)
    }

    /// Borrows mutable gameobject field accessors.
    pub fn game_object_fields_mut(&mut self) -> GameObjectFieldsMut<'_> {
        GameObjectFieldsMut::new(self)
    }
}
