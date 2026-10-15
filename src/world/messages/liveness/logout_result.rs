/// Lossless logout result word. No value selects a different body layout.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LogoutResult(u32);

impl LogoutResult {
    /// Successful logout request.
    pub const SUCCESS: Self = Self(0);
    /// Combat restriction.
    pub const COMBAT: Self = Self(1);
    /// Other restriction; no more specific gameplay meaning is imposed.
    pub const RESTRICTED: Self = Self(2);
    /// Jumping or falling restriction.
    pub const JUMPING_OR_FALLING: Self = Self(3);
    /// Constructs a result, retaining unknown values.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }
    /// Returns the complete raw word.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl From<u32> for LogoutResult {
    fn from(value: u32) -> Self {
        Self::new(value)
    }
}
