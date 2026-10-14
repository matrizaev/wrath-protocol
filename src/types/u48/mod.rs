use super::PrimitiveError;
use crate::codec::reader::Reader;

/// Unsigned six-byte little-endian wire integer.
///
/// The value preserves all 48 wire bits; construction rejects values outside
/// `0..=0x0000_FFFF_FFFF_FFFF`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct U48(u64);

impl U48 {
    /// Largest representable 48-bit unsigned value.
    pub const MAX: u64 = 0x0000_FFFF_FFFF_FFFF;

    /// Returns the validated integer value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Constructs a value from exactly six little-endian bytes.
    pub const fn from_le_bytes(bytes: [u8; 6]) -> Self {
        let [first, second, third, fourth, fifth, sixth] = bytes;
        Self(u64::from_le_bytes([
            first, second, third, fourth, fifth, sixth, 0, 0,
        ]))
    }

    /// Returns the value as exactly six little-endian bytes.
    #[must_use]
    pub const fn to_le_bytes(self) -> [u8; 6] {
        let [first, second, third, fourth, fifth, sixth, _, _] = self.0.to_le_bytes();
        [first, second, third, fourth, fifth, sixth]
    }

    /// Decodes exactly one six-byte little-endian value.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_le(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let value = Self::read_le(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn read_le(reader: &mut Reader<'_>) -> Result<Self, PrimitiveError> {
        Ok(Self::from_le_bytes(reader.read_array::<6>()?))
    }
}

impl TryFrom<u64> for U48 {
    type Error = PrimitiveError;

    /// Validates that `value` fits the native six-byte unsigned width.
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        if value > Self::MAX {
            return Err(PrimitiveError::WidthOverflow {
                field: "U48",
                actual: value,
                maximum: Self::MAX,
            });
        }
        Ok(Self(value))
    }
}
