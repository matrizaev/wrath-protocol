use super::ReadError;

/// Checked cursor over a borrowed byte slice.
#[derive(Debug)]
pub(crate) struct Reader<'a> {
    input: &'a [u8],
    offset: usize,
    end: usize,
}

impl<'a> Reader<'a> {
    /// Creates a cursor at the start of `input`.
    pub(crate) const fn new(input: &'a [u8]) -> Self {
        Self {
            input,
            offset: 0,
            end: input.len(),
        }
    }

    fn checked_region(&self, length: usize) -> Result<(usize, &'a [u8]), ReadError> {
        let start = self.offset;
        let end = start.checked_add(length).ok_or(ReadError::LengthOverflow {
            field: "reader slice end",
        })?;
        let remaining = self
            .end
            .checked_sub(start)
            .ok_or(ReadError::LengthOverflow {
                field: "reader cursor",
            })?;
        if end > self.end {
            return Err(ReadError::Truncated {
                offset: start,
                needed: length,
                remaining,
            });
        }
        let bytes = self
            .input
            .get(start..end)
            .ok_or(ReadError::LengthOverflow {
                field: "reader slice boundary",
            })?;
        Ok((end, bytes))
    }

    /// Creates a bounded child over exactly `length` bytes.
    ///
    /// Failure leaves this reader unchanged. Success advances this reader by
    /// `length` before the child is parsed; child parse failure is not retry-safe.
    pub(crate) fn subreader(&mut self, length: usize) -> Result<Self, ReadError> {
        let start = self.offset;
        let (end, _) = self.checked_region(length)?;
        self.offset = end;
        Ok(Self {
            input: self.input,
            offset: start,
            end,
        })
    }

    /// Borrows exactly `length` remaining bytes without advancing the cursor.
    pub(crate) fn peek(&self, length: usize) -> Result<&'a [u8], ReadError> {
        self.checked_region(length).map(|(_, bytes)| bytes)
    }

    /// Peeks one little-endian u32 without advancing the cursor.
    pub(crate) fn peek_u32_le(&self) -> Result<u32, ReadError> {
        let bytes = self.peek(4)?;
        let array = <&[u8; 4]>::try_from(bytes).map_err(|_| ReadError::LengthOverflow {
            field: "u32 peek width",
        })?;
        Ok(u32::from_le_bytes(*array))
    }

    /// Requires at least `length` bytes remain without advancing the cursor.
    pub(crate) fn require_remaining(&self, length: usize) -> Result<(), ReadError> {
        let remaining = self.remaining()?;
        if length > remaining {
            return Err(ReadError::Truncated {
                offset: self.offset,
                needed: length,
                remaining,
            });
        }
        Ok(())
    }

    /// Requires a counted collection's minimum encoded width to fit before
    /// callers allocate or iterate. Failure leaves this reader unchanged.
    pub(crate) fn require_count_fits(
        &self,
        count: usize,
        minimum_element_length: usize,
        minimum_remaining: usize,
    ) -> Result<(), ReadError> {
        let elements_length =
            count
                .checked_mul(minimum_element_length)
                .ok_or(ReadError::LengthOverflow {
                    field: "counted collection minimum length",
                })?;
        let required_length =
            elements_length
                .checked_add(minimum_remaining)
                .ok_or(ReadError::LengthOverflow {
                    field: "counted collection suffix length",
                })?;
        self.require_remaining(required_length)
    }

    /// Returns bytes remaining in this bounded region.
    pub(crate) fn remaining(&self) -> Result<usize, ReadError> {
        self.end
            .checked_sub(self.offset)
            .ok_or(ReadError::LengthOverflow {
                field: "reader remaining length",
            })
    }

    /// Reads bytes through the first NUL within this bounded region.
    ///
    /// Missing terminators return an error without advancing the cursor.
    pub(crate) fn c_string(&mut self) -> Result<&'a [u8], ReadError> {
        let start = self.offset;
        let remaining = self
            .input
            .get(start..self.end)
            .ok_or(ReadError::LengthOverflow {
                field: "reader string region",
            })?;
        let terminator = remaining
            .iter()
            .position(|byte| *byte == 0)
            .ok_or(ReadError::MissingTerminator { offset: start })?;
        let value = remaining
            .get(..terminator)
            .ok_or(ReadError::LengthOverflow {
                field: "reader string value",
            })?;
        let consumed = terminator.checked_add(1).ok_or(ReadError::LengthOverflow {
            field: "reader string terminator",
        })?;
        self.offset = start
            .checked_add(consumed)
            .ok_or(ReadError::LengthOverflow {
                field: "reader string end",
            })?;
        Ok(value)
    }

    /// Reads a NUL-terminated string while preserving a required suffix.
    ///
    /// Failure leaves the cursor unchanged. The field must contain a NUL
    /// before `minimum_remaining` bytes reserved for later fields.
    pub(crate) fn c_string_with_minimum_remaining(
        &mut self,
        minimum_remaining: usize,
    ) -> Result<&'a [u8], ReadError> {
        let start = self.offset;
        let minimum_field_length =
            minimum_remaining
                .checked_add(1)
                .ok_or(ReadError::LengthOverflow {
                    field: "C string with required suffix",
                })?;
        self.require_remaining(minimum_field_length)?;
        let scan_length =
            self.remaining()?
                .checked_sub(minimum_remaining)
                .ok_or(ReadError::LengthOverflow {
                    field: "C string suffix boundary",
                })?;
        let scanned = self.peek(scan_length)?;
        let terminator = scanned
            .iter()
            .position(|byte| *byte == 0)
            .ok_or(ReadError::MissingTerminator { offset: start })?;
        let value = scanned.get(..terminator).ok_or(ReadError::LengthOverflow {
            field: "C string value",
        })?;
        let consumed = terminator.checked_add(1).ok_or(ReadError::LengthOverflow {
            field: "C string terminator",
        })?;
        self.take(consumed)?;
        Ok(value)
    }

    /// Reads a NUL-terminated string only if its terminator fits within the
    /// maximum wire-byte width and leaves the required suffix available.
    ///
    /// The maximum includes the terminator. Failure leaves the cursor unchanged.
    pub(crate) fn c_string_with_wire_limit_and_minimum_remaining(
        &mut self,
        maximum_wire_len: usize,
        minimum_remaining: usize,
    ) -> Result<&'a [u8], ReadError> {
        let start = self.offset;
        let minimum_field_length =
            minimum_remaining
                .checked_add(1)
                .ok_or(ReadError::LengthOverflow {
                    field: "bounded C string with required suffix",
                })?;
        self.require_remaining(minimum_field_length)?;
        let available_field_length =
            self.remaining()?
                .checked_sub(minimum_remaining)
                .ok_or(ReadError::LengthOverflow {
                    field: "bounded C string suffix boundary",
                })?;
        let scan_length = available_field_length.min(maximum_wire_len);
        let scanned = self.peek(scan_length)?;
        let terminator = scanned
            .iter()
            .position(|byte| *byte == 0)
            .ok_or(ReadError::MissingTerminator { offset: start })?;
        let value = scanned.get(..terminator).ok_or(ReadError::LengthOverflow {
            field: "bounded C string value",
        })?;
        let consumed = terminator.checked_add(1).ok_or(ReadError::LengthOverflow {
            field: "bounded C string terminator",
        })?;
        self.take(consumed)?;
        Ok(value)
    }

    /// Reads a NUL-terminated string only if its terminator fits within the
    /// maximum wire-byte width.
    ///
    /// The maximum includes the terminator. Failure leaves the cursor unchanged.
    pub(crate) fn c_string_with_wire_limit(
        &mut self,
        maximum_wire_len: usize,
    ) -> Result<&'a [u8], ReadError> {
        let start = self.offset;
        let remaining = self.remaining()?;
        let scan_length = remaining.min(maximum_wire_len);
        let scanned = self.peek(scan_length)?;
        let terminator = scanned
            .iter()
            .position(|byte| *byte == 0)
            .ok_or(ReadError::MissingTerminator { offset: start })?;
        let value = scanned.get(..terminator).ok_or(ReadError::LengthOverflow {
            field: "bounded C string value",
        })?;
        let consumed = terminator.checked_add(1).ok_or(ReadError::LengthOverflow {
            field: "bounded C string terminator",
        })?;
        self.take(consumed)?;
        Ok(value)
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

    /// Copies exactly `length` bytes into an owned buffer.
    ///
    /// Allocation and bounds failures leave this reader unchanged.
    pub(crate) fn take_owned(&mut self, length: usize) -> Result<Vec<u8>, ReadError> {
        let (end, bytes) = self.checked_region(length)?;
        let mut owned = Vec::new();
        owned
            .try_reserve_exact(length)
            .map_err(|source| ReadError::Allocation { source })?;
        owned.extend_from_slice(bytes);
        self.offset = end;
        Ok(owned)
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

    /// Reads `count` little-endian `u32` values while preserving a required suffix.
    ///
    /// Bounds and allocation are validated before this reader advances. Count
    /// multiplication and suffix addition use checked arithmetic.
    pub(crate) fn read_u32_vec(
        &mut self,
        count: usize,
        minimum_remaining: usize,
    ) -> Result<Vec<u32>, ReadError> {
        let values_length = count.checked_mul(4).ok_or(ReadError::LengthOverflow {
            field: "u32 list byte length",
        })?;
        let required_length =
            values_length
                .checked_add(minimum_remaining)
                .ok_or(ReadError::LengthOverflow {
                    field: "u32 list with required suffix",
                })?;
        let (required_end, required_bytes) = self.checked_region(required_length)?;
        let values_bytes =
            required_bytes
                .get(..values_length)
                .ok_or(ReadError::LengthOverflow {
                    field: "u32 list byte boundary",
                })?;
        let (chunks, remainder) = values_bytes.as_chunks::<4>();
        if !remainder.is_empty() {
            return Err(ReadError::LengthOverflow {
                field: "u32 list element width",
            });
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(count)
            .map_err(|source| ReadError::Allocation { source })?;
        for chunk in chunks {
            values.push(u32::from_le_bytes(*chunk));
        }
        if values.len() != count {
            return Err(ReadError::LengthOverflow {
                field: "u32 list element count",
            });
        }
        self.offset =
            required_end
                .checked_sub(minimum_remaining)
                .ok_or(ReadError::LengthOverflow {
                    field: "u32 list committed cursor",
                })?;
        Ok(values)
    }

    /// Reads an unsigned little-endian 64-bit integer.
    pub(crate) fn read_u64_le(&mut self) -> Result<u64, ReadError> {
        self.read_array::<8>().map(u64::from_le_bytes)
    }

    /// Reads a signed little-endian 32-bit integer.
    pub(crate) fn read_i32_le(&mut self) -> Result<i32, ReadError> {
        self.read_array::<4>().map(i32::from_le_bytes)
    }

    /// Returns the absolute offset into the original input slice.
    pub(crate) const fn position(&self) -> usize {
        self.offset
    }

    /// Rejects any bytes left in this bounded region.
    pub(crate) fn finish(&self) -> Result<(), ReadError> {
        let remaining = self
            .input
            .get(self.offset..self.end)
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
