/// Lossless IEEE-754 binary32 representation stored as its raw wire word.
///
use super::PrimitiveError;
use crate::codec::reader::Reader;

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

    /// Decodes exactly one little-endian IEEE-754 binary32 word.
    ///
    /// No floating-point operation is performed, so every NaN payload and
    /// signed zero survives unchanged. Trailing bytes are rejected.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_le(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let value = Self::from_bits(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact four-byte little-endian representation.
    #[must_use]
    pub const fn to_le_bytes(self) -> [u8; 4] {
        self.0.to_le_bytes()
    }
}
