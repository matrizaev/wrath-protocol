//! Lossless identifiers used by build-12340 spellbook messages.

/// Lossless raw skill-line identifier.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct SkillId(u32);

impl SkillId {
    /// Constructs identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns raw skill-line identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Lossless raw talent identifier.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct TalentId(u32);

impl TalentId {
    /// Constructs identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns raw talent identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}
