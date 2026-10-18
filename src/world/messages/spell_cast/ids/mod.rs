/// Lossless raw `u32` spell identifier.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct SpellId(u32);

impl SpellId {
    /// Constructs a spell identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw spell identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}
