use super::SplineError;
use crate::types::{F32Bits, PackedVector3};

/// Signed 11/11/10-bit quarter-unit midpoint offset, not an absolute path node.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PackedOffset(PackedVector3);
impl PackedOffset {
    /// Preserves any raw packed word.
    pub const fn from_bits(bits: u32) -> Self {
        Self(PackedVector3::from_bits(bits))
    }
    /// Raw word in native component order.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0.bits()
    }
    /// Sign-extended quarter-unit counts, before scaling by 0.25.
    #[must_use]
    pub fn quantized_components(self) -> [i16; 3] {
        self.0.quantized_components()
    }
    /// Constructs checked signed quarter-unit counts.
    /// # Errors
    /// Rejects x/y outside -1024..=1023 or z outside -512..=511.
    pub fn from_quantized(components: [i16; 3]) -> Result<Self, SplineError> {
        Ok(Self(PackedVector3::from_quantized(components)?))
    }
    /// Quantizes finite offsets toward zero, rejecting excessive components.
    ///
    /// Bounds apply after quantization, so e.g.255.99 quantizes to255.75.
    /// # Errors
    /// Returns axis-specific original raw bits for nonfinite/out-of-range input.
    pub fn try_from_offsets(offsets: [F32Bits; 3]) -> Result<Self, SplineError> {
        let [x, y, z] = offsets;
        Self::from_quantized([
            quantize("x", x, -1024, 1023)?,
            quantize("y", y, -1024, 1023)?,
            quantize("z", z, -512, 511)?,
        ])
    }
}

fn quantize(
    component: &'static str,
    value: F32Bits,
    min: i16,
    max: i16,
) -> Result<i16, SplineError> {
    let scaled = (value.as_f32() / 0.25).trunc();
    let error = || SplineError::Offset { component, value };
    if !scaled.is_finite() || scaled < f32::from(min) || scaled > f32::from(max) {
        return Err(error());
    }
    // Bounded integer search avoids Rust's saturating/lossy float-to-int casts.
    // All candidate integers fit exactly in binary32; at most twelve probes.
    let mut low = min;
    let mut high = max;
    while low <= high {
        let middle = low
            .checked_add(high.checked_sub(low).ok_or_else(error)? / 2)
            .ok_or_else(error)?;
        match f32::from(middle).partial_cmp(&scaled) {
            Some(std::cmp::Ordering::Equal) => return Ok(middle),
            Some(std::cmp::Ordering::Less) => low = middle.checked_add(1).ok_or_else(error)?,
            Some(std::cmp::Ordering::Greater) => high = middle.checked_sub(1).ok_or_else(error)?,
            None => return Err(error()),
        }
    }
    Err(error())
}
