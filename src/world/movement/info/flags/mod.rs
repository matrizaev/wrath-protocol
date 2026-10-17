/// Physical u32 primary movement mask, retaining every bit.
///
/// Constants identify reviewed layout selectors; other motion bits remain raw
/// metadata, never exclusive discriminants or gameplay validation rules.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct MovementFlags(u32);

impl MovementFlags {
    /// Selects packed transport data.
    pub const ON_TRANSPORT: Self = Self(0x0000_0200);
    /// Selects four jump words.
    pub const FALLING: Self = Self(0x0000_1000);
    /// Selects one pitch word (OR with FLYING and extra `ALWAYS_ALLOW_PITCHING`).
    pub const SWIMMING: Self = Self(0x0020_0000);
    /// Selects one pitch word (OR with SWIMMING and extra `ALWAYS_ALLOW_PITCHING`).
    pub const FLYING: Self = Self(0x0200_0000);
    /// Selects the final spline-elevation word.
    pub const SPLINE_ELEVATION: Self = Self(0x0400_0000);
    /// Selects create-object spline state after the nine movement rates.
    pub const SPLINE_ENABLED: Self = Self(0x0800_0000);

    /// Constructs a mask without discarding unknown bits.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }
    /// Returns all physical mask bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }
    /// Tests whether all supplied bits are present.
    #[must_use]
    pub const fn contains(self, flags: Self) -> bool {
        self.0 & flags.0 == flags.0
    }
}

/// Physical u16 extra movement mask, separate from the primary u32 mask.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct ExtraMovementFlags(u16);

impl ExtraMovementFlags {
    /// Selects one pitch word, even without swimming or flying.
    pub const ALWAYS_ALLOW_PITCHING: Self = Self(0x0020);
    /// Selects time2 only when primary `ON_TRANSPORT` is also set.
    pub const INTERPOLATED_MOVEMENT: Self = Self(0x0400);

    /// Constructs a mask without discarding unknown bits.
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }
    /// Returns all physical extra-mask bits.
    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }
    /// Tests whether all supplied bits are present.
    #[must_use]
    pub const fn contains(self, flags: Self) -> bool {
        self.0 & flags.0 == flags.0
    }
}
