use super::{F32Bits, PrimitiveError};
use crate::codec::reader::Reader;

/// Two-component vector of lossless IEEE-754 binary32 words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct Vector2([F32Bits; 2]);

impl Vector2 {
    /// Exact encoded size in bytes.
    pub const ENCODED_LEN: usize = 8;

    /// Constructs a vector from its two raw float components.
    pub const fn new(components: [F32Bits; 2]) -> Self {
        Self(components)
    }

    /// Borrows the x/y component words in wire order.
    #[must_use]
    pub const fn components(&self) -> &[F32Bits; 2] {
        &self.0
    }

    /// Decodes exactly two little-endian binary32 words.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_le(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let vector = Self::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        reader.finish()?;
        Ok(vector)
    }

    /// Encodes x/y as exactly eight little-endian bytes without allocation.
    #[must_use]
    pub fn encode_le(self) -> [u8; Self::ENCODED_LEN] {
        let mut output = [0; Self::ENCODED_LEN];
        for (target, byte) in output
            .iter_mut()
            .zip(self.0.iter().flat_map(|component| component.to_le_bytes()))
        {
            *target = byte;
        }
        output
    }
}

/// Three-component vector of lossless IEEE-754 binary32 words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct Vector3([F32Bits; 3]);

impl Vector3 {
    /// Exact encoded size in bytes.
    pub const ENCODED_LEN: usize = 12;

    /// Constructs a vector from its three raw float components.
    pub const fn new(components: [F32Bits; 3]) -> Self {
        Self(components)
    }

    /// Borrows the x/y/z component words in wire order.
    #[must_use]
    pub const fn components(&self) -> &[F32Bits; 3] {
        &self.0
    }

    /// Decodes exactly three little-endian binary32 words.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_le(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let vector = Self::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        reader.finish()?;
        Ok(vector)
    }

    /// Encodes x/y/z as exactly twelve little-endian bytes without allocation.
    #[must_use]
    pub fn encode_le(self) -> [u8; Self::ENCODED_LEN] {
        let mut output = [0; Self::ENCODED_LEN];
        for (target, byte) in output
            .iter_mut()
            .zip(self.0.iter().flat_map(|component| component.to_le_bytes()))
        {
            *target = byte;
        }
        output
    }
}

/// Four-component vector of lossless IEEE-754 binary32 words.
///
/// The fourth wire word is orientation; this is not a quaternion representation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct Vector4([F32Bits; 4]);

impl Vector4 {
    /// Exact encoded size in bytes.
    pub const ENCODED_LEN: usize = 16;

    /// Constructs a vector from its four raw float components.
    pub const fn new(components: [F32Bits; 4]) -> Self {
        Self(components)
    }

    /// Borrows x/y/z/orientation component words in wire order.
    #[must_use]
    pub const fn components(&self) -> &[F32Bits; 4] {
        &self.0
    }

    /// Decodes exactly four little-endian binary32 words.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_le(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let vector = Self::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        reader.finish()?;
        Ok(vector)
    }

    /// Encodes x/y/z/orientation as exactly sixteen little-endian bytes
    /// without allocation.
    #[must_use]
    pub fn encode_le(self) -> [u8; Self::ENCODED_LEN] {
        let mut output = [0; Self::ENCODED_LEN];
        for (target, byte) in output
            .iter_mut()
            .zip(self.0.iter().flat_map(|component| component.to_le_bytes()))
        {
            *target = byte;
        }
        output
    }
}
