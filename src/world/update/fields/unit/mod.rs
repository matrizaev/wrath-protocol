use super::{ObjectFields, ObjectFieldsMut, UpdateFields};

mod unit_fields;
mod unit_fields_mut_0;
mod unit_fields_mut_1;

/// Immutable unit update-field view over sparse raw values.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct UnitFields<'a> {
    pub(super) fields: &'a UpdateFields,
}

impl<'a> UnitFields<'a> {
    pub(super) const fn new(fields: &'a UpdateFields) -> Self {
        Self { fields }
    }

    /// Returns inherited object fields using absolute native indices.
    pub fn object_fields(&self) -> ObjectFields<'_> {
        ObjectFields::new(self.fields)
    }
}

/// Mutable unit update-field view over sparse raw values.
#[derive(Debug)]
#[must_use]
pub struct UnitFieldsMut<'a> {
    pub(super) fields: &'a mut UpdateFields,
}

impl<'a> UnitFieldsMut<'a> {
    pub(super) fn new(fields: &'a mut UpdateFields) -> Self {
        Self { fields }
    }

    /// Borrows immutable values through the matching named view.
    pub fn as_fields(&self) -> UnitFields<'_> {
        UnitFields::new(self.fields)
    }

    /// Returns mutable inherited object fields using absolute native indices.
    pub fn object_fields(&mut self) -> ObjectFieldsMut<'_> {
        ObjectFieldsMut::new(self.fields)
    }
}

impl UpdateFields {
    /// Borrows immutable unit field accessors.
    pub const fn unit_fields(&self) -> UnitFields<'_> {
        UnitFields::new(self)
    }

    /// Borrows mutable unit field accessors.
    pub fn unit_fields_mut(&mut self) -> UnitFieldsMut<'_> {
        UnitFieldsMut::new(self)
    }
}
