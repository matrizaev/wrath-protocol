//! Shared raw ammo words selected in spell cast/start/go bodies.

/// Display and inventory-type words selected by spell AMMO flag.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellAmmo {
    display_id: u32,
    inventory_type: u32,
}

impl SpellAmmo {
    /// Constructs raw ammo metadata without catalog validation.
    pub const fn new(display_id: u32, inventory_type: u32) -> Self {
        Self {
            display_id,
            inventory_type,
        }
    }

    /// Returns the raw ammo display ID.
    #[must_use]
    pub const fn display_id(self) -> u32 {
        self.display_id
    }

    /// Returns the raw inventory-type word.
    #[must_use]
    pub const fn inventory_type(self) -> u32 {
        self.inventory_type
    }
}
