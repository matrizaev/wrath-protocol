use std::collections::TryReserveError;

use super::PrimitiveError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Owned raw bytes stored without their required wire NUL terminator.
///
/// Values are not interpreted as UTF-8. Field-specific protocol boundaries
/// apply limits separately; this shared primitive has no global byte cap.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct WireCString {
    bytes: Vec<u8>,
}

impl WireCString {
    /// Copies raw bytes into an owned NUL-terminated wire value.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::InteriorNul`] if `bytes` contains NUL, or
    /// [`PrimitiveError::Allocation`] if owned storage cannot be reserved.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, PrimitiveError> {
        if let Some(offset) = bytes.iter().position(|byte| *byte == 0) {
            return Err(PrimitiveError::InteriorNul { offset });
        }
        Ok(Self {
            bytes: copy_bytes(bytes)?,
        })
    }

    /// Borrows the field bytes, excluding its wire NUL terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Decodes one NUL-terminated byte string and rejects any trailing bytes.
    ///
    /// The first NUL terminates the field. Bytes after it are not part of the
    /// string and cause complete decoding to fail.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for a missing terminator or trailing
    /// bytes, or [`PrimitiveError::Allocation`] if owned storage cannot be
    /// reserved.
    pub fn decode_nul(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let bytes = Self::read_terminated_bytes(&mut reader)?;
        reader.finish()?;
        Ok(Self {
            bytes: copy_bytes(bytes)?,
        })
    }

    /// Encodes the bytes followed by exactly one NUL terminator.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Write`] if output allocation fails or
    /// [`PrimitiveError::LengthOverflow`] if the terminator length overflows.
    pub fn encode_nul(&self) -> Result<Vec<u8>, PrimitiveError> {
        let length = self.encoded_nul_len()?;
        let mut writer = Writer::with_capacity(length)?;
        self.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }

    /// Returns the checked encoded length including one NUL terminator.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::LengthOverflow`] if terminator addition
    /// cannot be represented by `usize`.
    pub fn encoded_nul_len(&self) -> Result<usize, PrimitiveError> {
        self.bytes
            .len()
            .checked_add(1)
            .ok_or(PrimitiveError::LengthOverflow {
                field: "NUL-terminated string",
            })
    }

    /// Compatibility alias for the checked NUL-inclusive encoded length.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::LengthOverflow`] if terminator addition
    /// cannot be represented by `usize`.
    pub fn encoded_len(&self) -> Result<usize, PrimitiveError> {
        self.encoded_nul_len()
    }

    pub(crate) fn read_terminated_bytes<'a>(
        reader: &mut Reader<'a>,
    ) -> Result<&'a [u8], PrimitiveError> {
        Ok(reader.c_string()?)
    }

    /// Reads one owned C string while preserving a required suffix.
    ///
    /// Terminator/bounds errors leave the reader unchanged. Allocation failure
    /// is returned after consuming the field; no cursor rollback is attempted.
    pub(crate) fn read_from_reader_with_minimum_remaining(
        reader: &mut Reader<'_>,
        minimum_remaining: usize,
    ) -> Result<Self, PrimitiveError> {
        let bytes = reader.c_string_with_minimum_remaining(minimum_remaining)?;
        Ok(Self {
            bytes: copy_bytes(bytes)?,
        })
    }

    /// Reads one bounded owned C string while preserving a required suffix.
    ///
    /// Terminator/bounds errors leave the reader unchanged. Allocation failure
    /// is returned after consuming the field; no cursor rollback is attempted.
    pub(crate) fn read_from_reader_with_wire_limit_and_minimum_remaining(
        reader: &mut Reader<'_>,
        maximum_wire_len: usize,
        minimum_remaining: usize,
    ) -> Result<Self, PrimitiveError> {
        let bytes = reader
            .c_string_with_wire_limit_and_minimum_remaining(maximum_wire_len, minimum_remaining)?;
        Ok(Self {
            bytes: copy_bytes(bytes)?,
        })
    }

    /// Reads one bounded owned C string, including its required wire NUL.
    pub(crate) fn read_from_reader_with_wire_limit(
        reader: &mut Reader<'_>,
        maximum_wire_len: usize,
    ) -> Result<Self, PrimitiveError> {
        let bytes = reader.c_string_with_wire_limit(maximum_wire_len)?;
        Ok(Self {
            bytes: copy_bytes(bytes)?,
        })
    }

    pub(crate) fn write_terminated(&self, writer: &mut Writer) -> Result<(), PrimitiveError> {
        writer.write_bytes(&self.bytes)?;
        writer.write_u8(0)?;
        Ok(())
    }
}

impl TryFrom<Vec<u8>> for WireCString {
    type Error = PrimitiveError;

    /// Validates an owned raw byte vector without interpreting its encoding.
    fn try_from(bytes: Vec<u8>) -> Result<Self, Self::Error> {
        if let Some(offset) = bytes.iter().position(|byte| *byte == 0) {
            return Err(PrimitiveError::InteriorNul { offset });
        }
        Ok(Self { bytes })
    }
}

/// Owned bytes encoded as a u32-length-prefixed NUL-terminated span.
///
/// The little-endian count includes exactly one required final NUL byte. Stored
/// bytes exclude that final terminator but may contain interior NULs and need
/// not be UTF-8. This is distinct from [`WireCString`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct WireSizedNul {
    bytes: Vec<u8>,
    count: u32,
    encoded_len: usize,
}

impl WireSizedNul {
    /// Borrows stored bytes, excluding the required final terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Decodes a complete u32-counted NUL-terminated span.
    ///
    /// The count is little-endian and includes its final required NUL. The
    /// decoder checks the complete declared region before allocating and
    /// rejects trailing bytes.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::InvalidSizedNulLength`] for count zero,
    /// [`PrimitiveError::InvalidTerminator`] for a nonzero final byte,
    /// [`PrimitiveError::Read`] for truncation, trailing bytes, or reader offset
    /// overflow (including a `u32::MAX` count on 32-bit hosts),
    /// [`PrimitiveError::LengthOverflow`] for primitive-local checked arithmetic,
    /// or [`PrimitiveError::Allocation`] if owned storage cannot be reserved.
    pub fn decode_u32_nul(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let bytes = Self::read_u32_nul(&mut reader)?;
        reader.finish()?;
        Self::try_from(copy_bytes(bytes)?)
    }

    /// Reads a sized-NUL field while reserving space for a required following
    /// wire suffix before copying the counted bytes.
    pub(crate) fn read_u32_nul_with_minimum_remaining(
        reader: &mut Reader<'_>,
        minimum_remaining: usize,
    ) -> Result<Self, PrimitiveError> {
        let bytes = Self::read_u32_nul_bytes_with_minimum_remaining(reader, minimum_remaining)?;
        Self::try_from(copy_bytes(bytes)?)
    }

    /// Encodes u32 little-endian count including one required final NUL.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Write`] if output allocation fails.
    pub fn encode_u32_nul(&self) -> Result<Vec<u8>, PrimitiveError> {
        let mut writer = Writer::with_capacity(self.encoded_len)?;
        self.write_u32_nul(&mut writer)?;
        Ok(writer.finish())
    }

    pub(crate) fn write_u32_nul(&self, writer: &mut Writer) -> Result<(), PrimitiveError> {
        writer.write_u32_le(self.count)?;
        writer.write_bytes(&self.bytes)?;
        writer.write_u8(0)?;
        Ok(())
    }

    /// Returns the complete encoded length including the four-byte count.
    #[must_use]
    pub const fn encoded_u32_nul_len(&self) -> usize {
        self.encoded_len
    }

    fn read_u32_nul<'a>(reader: &mut Reader<'a>) -> Result<&'a [u8], PrimitiveError> {
        Self::read_u32_nul_bytes_with_minimum_remaining(reader, 0)
    }

    fn read_u32_nul_bytes_with_minimum_remaining<'a>(
        reader: &mut Reader<'a>,
        minimum_remaining: usize,
    ) -> Result<&'a [u8], PrimitiveError> {
        let count = reader.read_u32_le()?;
        if count == 0 {
            return Err(PrimitiveError::InvalidSizedNulLength { actual: count });
        }
        let region_length = usize::try_from(count).map_err(|_| PrimitiveError::LengthOverflow {
            field: "sized-NUL declared region",
        })?;
        let region = reader.take_with_minimum_remaining(region_length, minimum_remaining)?;
        let actual = region
            .last()
            .copied()
            .ok_or(PrimitiveError::LengthOverflow {
                field: "sized-NUL terminator lookup",
            })?;
        if actual != 0 {
            let offset =
                reader
                    .position()
                    .checked_sub(1)
                    .ok_or(PrimitiveError::LengthOverflow {
                        field: "sized-NUL terminator offset",
                    })?;
            return Err(PrimitiveError::InvalidTerminator { offset, actual });
        }
        let content_length =
            region_length
                .checked_sub(1)
                .ok_or(PrimitiveError::LengthOverflow {
                    field: "sized-NUL content length",
                })?;
        region
            .get(..content_length)
            .ok_or(PrimitiveError::LengthOverflow {
                field: "sized-NUL content boundary",
            })
    }
}

impl TryFrom<Vec<u8>> for WireSizedNul {
    type Error = PrimitiveError;

    /// Validates and stores raw content, deriving the checked wire count.
    fn try_from(bytes: Vec<u8>) -> Result<Self, Self::Error> {
        let count_length = bytes
            .len()
            .checked_add(1)
            .ok_or(PrimitiveError::LengthOverflow {
                field: "sized-NUL count",
            })?;
        let actual = u64::try_from(count_length).map_err(|_| PrimitiveError::LengthOverflow {
            field: "sized-NUL count diagnostic",
        })?;
        let count = u32::try_from(count_length).map_err(|_| PrimitiveError::WidthOverflow {
            field: "sized-NUL length",
            actual,
            maximum: u64::from(u32::MAX),
        })?;
        let encoded_len =
            4_usize
                .checked_add(count_length)
                .ok_or(PrimitiveError::LengthOverflow {
                    field: "sized-NUL encoded length",
                })?;
        Ok(Self {
            bytes,
            count,
            encoded_len,
        })
    }
}

fn copy_bytes(bytes: &[u8]) -> Result<Vec<u8>, PrimitiveError> {
    let mut owned = Vec::new();
    owned
        .try_reserve_exact(bytes.len())
        .map_err(|source: TryReserveError| PrimitiveError::Allocation { source })?;
    owned.extend_from_slice(bytes);
    Ok(owned)
}
