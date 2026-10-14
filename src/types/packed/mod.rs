use super::PrimitiveError;
use crate::codec::reader::Reader;

/// Raw 32-bit packed signed XYZ quarter-unit vector.
///
/// Components use signed two's-complement widths 11/11/10 in bit ranges
/// 0..10, 11..21, and 22..31. This preserves the native packed word without
/// converting to absolute coordinates or spline policy.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PackedVector3(u32);

impl PackedVector3 {
    /// Constructs a value from every possible raw packed word.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Returns the complete raw packed word.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Decodes exactly one little-endian packed vector word.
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

    /// Returns the exact four-byte little-endian packed word.
    #[must_use]
    pub const fn to_le_bytes(self) -> [u8; 4] {
        self.0.to_le_bytes()
    }

    /// Returns sign-extended x, y, and z integer units.
    ///
    /// Multiply each component by 0.25 for its native quarter-unit value.
    #[must_use]
    pub fn quantized_components(self) -> [i16; 3] {
        let x = self.0 & 0x7FF;
        let y = (self.0 >> 11) & 0x7FF;
        let z = (self.0 >> 22) & 0x3FF;
        [sign_extend_11(x), sign_extend_11(y), sign_extend_10(z)]
    }

    /// Packs signed integer components after validating native widths.
    ///
    /// Values represent quarter-unit counts; this constructor does not quantize
    /// floating-point coordinates or wrap out-of-range input.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::ComponentOutOfRange`] for any component
    /// outside x/y `-1024..=1023` or z `-512..=511`.
    pub fn from_quantized(components: [i16; 3]) -> Result<Self, PrimitiveError> {
        let [x, y, z] = components;
        validate_component("x", x, -1024, 1023)?;
        validate_component("y", y, -1024, 1023)?;
        validate_component("z", z, -512, 511)?;

        let x_bits = u32::from(u16::from_le_bytes(x.to_le_bytes()) & 0x07FF);
        let y_bits = u32::from(u16::from_le_bytes(y.to_le_bytes()) & 0x07FF);
        let z_bits = u32::from(u16::from_le_bytes(z.to_le_bytes()) & 0x03FF);
        Ok(Self(x_bits | (y_bits << 11) | (z_bits << 22)))
    }
}

/// Raw eight-byte packed rotation word.
///
/// The representation preserves every bit and exposes only native component
/// masks. It does not decode or normalize a quaternion or apply a w-sign rule.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PackedRotation(u64);

impl PackedRotation {
    /// Constructs a rotation from every possible raw 64-bit word.
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Returns the complete raw rotation word.
    #[must_use]
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Decodes exactly one eight-byte little-endian rotation word.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_le(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let value = Self::from_bits(reader.read_u64_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact eight-byte little-endian rotation word.
    #[must_use]
    pub const fn to_le_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }

    /// Returns raw z component bits 0..20.
    #[must_use]
    pub const fn z_bits(self) -> u32 {
        low_u32(self.0 & 0x1F_FFFF)
    }

    /// Returns raw y component bits 21..41.
    #[must_use]
    pub const fn y_bits(self) -> u32 {
        low_u32((self.0 >> 21) & 0x1F_FFFF)
    }

    /// Returns raw x component bits 42..63.
    #[must_use]
    pub const fn x_bits(self) -> u32 {
        low_u32((self.0 >> 42) & 0x3F_FFFF)
    }
}

fn validate_component(
    component: &'static str,
    actual: i16,
    min: i16,
    max: i16,
) -> Result<(), PrimitiveError> {
    if actual < min || actual > max {
        return Err(PrimitiveError::ComponentOutOfRange {
            component,
            actual,
            min,
            max,
        });
    }
    Ok(())
}

const fn sign_extend_11(raw: u32) -> i16 {
    let [low, upper, _, _] = raw.to_le_bytes();
    let upper = if raw & 0x400 != 0 {
        upper | 0xF8
    } else {
        upper
    };
    i16::from_le_bytes([low, upper])
}

const fn sign_extend_10(raw: u32) -> i16 {
    let [low, upper, _, _] = raw.to_le_bytes();
    let upper = if raw & 0x200 != 0 {
        upper | 0xFC
    } else {
        upper
    };
    i16::from_le_bytes([low, upper])
}

const fn low_u32(value: u64) -> u32 {
    let [first, second, third, fourth, _, _, _, _] = value.to_le_bytes();
    u32::from_le_bytes([first, second, third, fourth])
}
