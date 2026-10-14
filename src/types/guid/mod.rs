use super::PrimitiveError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Lossless semantic 64-bit object GUID.
///
/// A full GUID is exactly eight little-endian bytes. Packed GUID fields use a
/// mask byte followed by selected octets from least to most significant;
/// decoding accepts selected zero octets, while encoding omits them.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct Guid(u64);

impl Guid {
    /// Constructs a GUID from its complete raw 64-bit value.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the complete raw GUID value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Constructs a GUID from exactly eight little-endian bytes.
    pub const fn from_full_bytes(bytes: [u8; 8]) -> Self {
        Self(u64::from_le_bytes(bytes))
    }

    /// Returns the GUID as eight little-endian bytes.
    #[must_use]
    pub const fn to_full_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }

    /// Decodes exactly one eight-byte little-endian GUID.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_full(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let value = Self::read_full(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    /// Decodes one mask-prefixed GUID and rejects trailing bytes.
    ///
    /// Selected octets are read low-to-high. Noncanonical selected zero
    /// octets are accepted and contribute no value; [`Self::encode_packed`]
    /// emits canonical bytes with zero octets omitted.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for a missing mask, insufficient
    /// selected octets, or trailing bytes.
    pub fn decode_packed(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let value = Self::read_packed(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    /// Encodes a canonical packed GUID into owned bytes.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Write`] if output allocation fails.
    pub fn encode_packed(self) -> Result<Vec<u8>, PrimitiveError> {
        let mut writer = Writer::with_capacity(self.encoded_packed_len())?;
        self.write_packed(&mut writer)?;
        Ok(writer.finish())
    }

    /// Returns canonical packed length: one mask byte plus nonzero octets.
    #[must_use]
    pub fn encoded_packed_len(self) -> usize {
        self.to_full_bytes()
            .iter()
            .filter(|byte| **byte != 0)
            .count()
            .saturating_add(1)
    }

    pub(crate) fn read_full(reader: &mut Reader<'_>) -> Result<Self, PrimitiveError> {
        Ok(Self::new(reader.read_u64_le()?))
    }

    pub(crate) fn read_packed(reader: &mut Reader<'_>) -> Result<Self, PrimitiveError> {
        let mask = reader.read_u8()?;
        let selected_count =
            usize::try_from(mask.count_ones()).map_err(|_| PrimitiveError::LengthOverflow {
                field: "packed GUID selected-octet count",
            })?;
        let selected = reader.take(selected_count)?;
        let mut selected_octets = selected.iter();
        let mut guid_bytes = [0; 8];

        for (index, slot) in guid_bytes.iter_mut().enumerate() {
            if mask & (1_u8 << index) != 0 {
                *slot = *selected_octets
                    .next()
                    .ok_or(PrimitiveError::LengthOverflow {
                        field: "packed GUID selected-octet mapping",
                    })?;
            }
        }

        Ok(Self::from_full_bytes(guid_bytes))
    }

    pub(crate) fn write_packed(self, writer: &mut Writer) -> Result<(), PrimitiveError> {
        let guid_bytes = self.to_full_bytes();
        let mut mask = 0_u8;

        for (index, byte) in guid_bytes.iter().enumerate() {
            if *byte != 0 {
                mask |= 1_u8 << index;
            }
        }

        writer.write_u8(mask)?;
        for (index, byte) in guid_bytes.iter().enumerate() {
            if mask & (1_u8 << index) != 0 {
                writer.write_u8(*byte)?;
            }
        }
        Ok(())
    }
}
