use super::{
    ItemFields, ItemFieldsMut, ObjectFields, ObjectFieldsMut, UpdateFieldError, UpdateFields,
    array_index, field_index, read_guid, read_i32, write_guid, write_i32,
};
use crate::types::Guid;

/// Immutable container update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ContainerFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> ContainerFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Returns inherited object fields using absolute native indices.
    pub fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }

    /// Returns inherited item fields using absolute native indices.
    pub fn item_fields(&self) -> ItemFields<'_> {
        ItemFields::new(self.fields)
    }

    /// Reads raw `CONTAINER_NUM_SLOTS` value.
    #[must_use]
    pub fn container_num_slots(&self) -> Option<i32> {
        read_i32(self.fields, field_index(64))
    }

    /// Reads `CONTAINER_SLOT` element; 36 two-word elements.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's checked index,
    /// multiword-presence, or temporary-allocation requirements fail.
    pub fn container_slot(&self, index: usize) -> Result<Option<Guid>, UpdateFieldError> {
        let index = array_index(66, index, 36, 2, "CONTAINER_SLOT")?;
        read_guid(self.fields, index)
    }
}

/// Mutable container update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct ContainerFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> ContainerFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> ContainerFields<'_> {
        ContainerFields::new(self.fields)
    }

    /// Returns mutable inherited object fields using absolute native indices.
    pub fn object_fields(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self.fields)
    }

    /// Returns mutable inherited item fields using absolute native indices.
    pub fn item_fields(&mut self) -> ItemFieldsMut<'_> {
        ItemFieldsMut::new(self.fields)
    }

    /// Sets raw `CONTAINER_NUM_SLOTS` value.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_container_num_slots(&mut self, value: i32) -> Result<(), UpdateFieldError> {
        write_i32(self.fields, field_index(64), value)
    }

    /// Sets `CONTAINER_SLOT` element transactionally.
    ///
    /// # Errors
    ///
    /// Returns a typed [`UpdateFieldError`] if this field's index/span
    /// validation or storage reservation fails. Validation and reservation
    /// precede mutation, so returned errors leave existing words unchanged.
    pub fn set_container_slot(
        &mut self,
        index: usize,
        value: Guid,
    ) -> Result<(), UpdateFieldError> {
        let index = array_index(66, index, 36, 2, "CONTAINER_SLOT")?;
        write_guid(self.fields, index, value)
    }
}

impl UpdateFields {
    /// Borrows immutable container field accessors.
    pub const fn container_fields(&self) -> ContainerFields<'_> {
        ContainerFields::new(self)
    }

    /// Borrows mutable container field accessors.
    pub fn container_fields_mut(&mut self) -> ContainerFieldsMut<'_> {
        ContainerFieldsMut::new(self)
    }
}
