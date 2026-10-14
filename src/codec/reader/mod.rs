use super::ReadError;

/// Checked cursor over a borrowed byte slice.
#[derive(Debug)]
pub(crate) struct Reader<'a> {
    input: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    /// Creates a cursor at the start of `input`.
    pub(crate) const fn new(input: &'a [u8]) -> Self {
        Self { input, offset: 0 }
    }

    fn checked_region(&self, length: usize) -> Result<(usize, &'a [u8]), ReadError> {
        let start = self.offset;
        let end = start.checked_add(length).ok_or(ReadError::LengthOverflow {
            field: "reader slice end",
        })?;
        let remaining = self.input.get(start..).ok_or(ReadError::LengthOverflow {
            field: "reader cursor",
        })?;
        let bytes = self.input.get(start..end).ok_or(ReadError::Truncated {
            offset: start,
            needed: length,
            remaining: remaining.len(),
        })?;
        Ok((end, bytes))
    }

    /// Borrows exactly `length` bytes, leaving the cursor unchanged on failure.
    pub(crate) fn take(&mut self, length: usize) -> Result<&'a [u8], ReadError> {
        let (end, bytes) = self.checked_region(length)?;
        self.offset = end;
        Ok(bytes)
    }

    /// Borrows a fixed-width byte array without advancing on conversion failure.
    pub(crate) fn take_array<const N: usize>(&mut self) -> Result<&'a [u8; N], ReadError> {
        let start = self.offset;
        let (end, bytes) = self.checked_region(N)?;
        let array = <&[u8; N]>::try_from(bytes).map_err(|_| ReadError::Truncated {
            offset: start,
            needed: N,
            remaining: bytes.len(),
        })?;
        self.offset = end;
        Ok(array)
    }

    /// Reads a fixed-width byte array without advancing on conversion failure.
    pub(crate) fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ReadError> {
        self.take_array::<N>().copied()
    }

    /// Takes a counted region only when `minimum_remaining` bytes also fit.
    pub(crate) fn take_with_minimum_remaining(
        &mut self,
        length: usize,
        minimum_remaining: usize,
    ) -> Result<&'a [u8], ReadError> {
        let required_length =
            length
                .checked_add(minimum_remaining)
                .ok_or(ReadError::LengthOverflow {
                    field: "counted region with required suffix",
                })?;
        let (required_end, required_region) = self.checked_region(required_length)?;
        let bytes = required_region
            .get(..length)
            .ok_or(ReadError::LengthOverflow {
                field: "counted region boundary",
            })?;
        let count_end =
            required_end
                .checked_sub(minimum_remaining)
                .ok_or(ReadError::LengthOverflow {
                    field: "counted region end",
                })?;
        self.offset = count_end;
        Ok(bytes)
    }

    /// Reads one byte.
    pub(crate) fn read_u8(&mut self) -> Result<u8, ReadError> {
        self.read_array::<1>().map(u8::from_le_bytes)
    }

    /// Reads an unsigned little-endian 16-bit integer.
    pub(crate) fn read_u16_le(&mut self) -> Result<u16, ReadError> {
        self.read_array::<2>().map(u16::from_le_bytes)
    }

    /// Reads an unsigned little-endian 32-bit integer.
    pub(crate) fn read_u32_le(&mut self) -> Result<u32, ReadError> {
        self.read_array::<4>().map(u32::from_le_bytes)
    }

    /// Reads an unsigned little-endian 64-bit integer.
    pub(crate) fn read_u64_le(&mut self) -> Result<u64, ReadError> {
        self.read_array::<8>().map(u64::from_le_bytes)
    }

    /// Reads a signed little-endian 32-bit integer.
    pub(crate) fn read_i32_le(&mut self) -> Result<i32, ReadError> {
        self.read_array::<4>().map(i32::from_le_bytes)
    }

    /// Returns number of bytes consumed from this bounded region.
    pub(crate) const fn position(&self) -> usize {
        self.offset
    }

    /// Rejects any bytes left in this bounded region.
    pub(crate) fn finish(&self) -> Result<(), ReadError> {
        let remaining = self
            .input
            .get(self.offset..)
            .ok_or(ReadError::LengthOverflow {
                field: "reader cursor",
            })?;
        if remaining.is_empty() {
            Ok(())
        } else {
            Err(ReadError::TrailingBytes {
                offset: self.offset,
                remaining: remaining.len(),
            })
        }
    }
}
