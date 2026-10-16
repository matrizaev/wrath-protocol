use super::{
    ObjectFields, ObjectFieldsMut, UpdateFieldError, UpdateFields, field_index, read_bytes,
    read_float, read_guid, read_i32, write_bytes, write_float, write_guid, write_i32,
};
use crate::types::{F32Bits, Guid};

/// Immutable dynamicobject update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct DynamicObjectFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> DynamicObjectFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Returns inherited object fields using absolute native indices.
    pub fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }

    /// Reads complete `DYNAMICOBJECT_CASTER` GUID, low word before high word.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn dynamicobject_caster(&self) -> Result<Option<Guid>, UpdateFieldError> {
        read_guid(self.fields, field_index(6))
    }

    /// Reads raw `DYNAMICOBJECT_BYTES` value.
    #[must_use]
    pub fn dynamicobject_bytes(&self) -> Option<[u8; 4]> {
        read_bytes(self.fields, field_index(8))
    }

    /// Reads raw `DYNAMICOBJECT_SPELLID` value.
    #[must_use]
    pub fn dynamicobject_spellid(&self) -> Option<i32> {
        read_i32(self.fields, field_index(9))
    }

    /// Reads raw `DYNAMICOBJECT_RADIUS` value.
    #[must_use]
    pub fn dynamicobject_radius(&self) -> Option<F32Bits> {
        read_float(self.fields, field_index(10))
    }

    /// Reads raw `DYNAMICOBJECT_CASTTIME` value.
    #[must_use]
    pub fn dynamicobject_casttime(&self) -> Option<i32> {
        read_i32(self.fields, field_index(11))
    }
}

/// Mutable dynamicobject update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct DynamicObjectFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> DynamicObjectFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> DynamicObjectFields<'_> {
        DynamicObjectFields::new(self.fields)
    }

    /// Returns mutable inherited object fields using absolute native indices.
    pub fn object_fields(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self.fields)
    }

    /// Sets complete `DYNAMICOBJECT_CASTER` GUID transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_dynamicobject_caster(&mut self, value: Guid) -> Result<(), UpdateFieldError> {
        write_guid(self.fields, field_index(6), value)
    }

    /// Sets raw `DYNAMICOBJECT_BYTES` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_dynamicobject_bytes(&mut self, value: [u8; 4]) -> Result<(), UpdateFieldError> {
        write_bytes(self.fields, field_index(8), value)
    }

    /// Sets raw `DYNAMICOBJECT_SPELLID` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_dynamicobject_spellid(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(9), value)
    }

    /// Sets raw `DYNAMICOBJECT_RADIUS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_dynamicobject_radius(&mut self, value: F32Bits) -> Result<(), UpdateFieldError> {
        write_float(self.fields, field_index(10), value)
    }

    /// Sets raw `DYNAMICOBJECT_CASTTIME` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_dynamicobject_casttime(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(11), value)
    }
}

impl UpdateFields {
    /// Borrows immutable dynamicobject field accessors.
    pub const fn dynamic_object_fields(&self) -> DynamicObjectFields<'_> {
        DynamicObjectFields::new(self)
    }

    /// Borrows mutable dynamicobject field accessors.
    pub fn dynamic_object_fields_mut(&mut self) -> DynamicObjectFieldsMut<'_> {
        DynamicObjectFieldsMut::new(self)
    }
}
