use super::{
    UpdateFieldError, UpdateFields, field_index, read_float, read_guid, read_i32, write_float,
    write_guid, write_i32,
};
use crate::types::{F32Bits, Guid};

/// Immutable object update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ObjectFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> ObjectFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Reads complete `OBJECT_GUID` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn object_guid(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(0))
    }

    /// Reads raw `OBJECT_TYPE` value.
    #[must_use]
    pub fn object_type(&self) -> Option<i32> {
        read_i32(self.fields, field_index(2))
    }

    /// Reads raw `OBJECT_ENTRY` value.
    #[must_use]
    pub fn object_entry(&self) -> Option<i32> {
        read_i32(self.fields, field_index(3))
    }

    /// Reads raw `OBJECT_SCALE_X` value.
    #[must_use]
    pub fn object_scale_x(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(4))
    }
}

/// Mutable object update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct ObjectFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> ObjectFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }

    /// Sets complete `OBJECT_GUID` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_object_guid(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(0), value)
    }

    /// Sets raw `OBJECT_TYPE` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_object_type(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(2), value)
    }

    /// Sets raw `OBJECT_ENTRY` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_object_entry(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(3), value)
    }

    /// Sets raw `OBJECT_SCALE_X` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_object_scale_x(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(4), value)
    }
}

impl UpdateFields {
    /// Borrows immutable object field accessors.
    pub const fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self)
    }

    /// Borrows mutable object field accessors.
    pub fn object_fields_mut(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self)
    }
}
