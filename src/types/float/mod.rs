/// Lossless IEEE-754 binary32 representation stored as its raw wire word.
///
/// Equality and hashing compare bits, preserving distinctions such as signed
/// zero and NaN payloads.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct F32Bits(u32);

impl F32Bits {
    /// Constructs a value from its raw 32-bit representation.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Returns the raw 32-bit representation.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Constructs a value from an IEEE-754 `f32` without additional checks.
    pub const fn from_f32(value: f32) -> Self {
        Self(value.to_bits())
    }

    /// Interprets the stored bits as an IEEE-754 `f32`.
    #[must_use]
    pub const fn as_f32(self) -> f32 {
        f32::from_bits(self.0)
    }
}
