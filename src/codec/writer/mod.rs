use std::collections::TryReserveError;

use super::WriteError;

/// Fallibly growing output buffer for complete codecs.
#[derive(Debug)]
pub(crate) struct Writer {
    output: Vec<u8>,
}

impl Writer {
    /// Creates an empty buffer with fallibly reserved capacity.
    pub(crate) fn with_capacity(capacity: usize) -> Result<Self, WriteError> {
        let mut output = Vec::new();
        output
            .try_reserve_exact(capacity)
            .map_err(|source| WriteError::Allocation { source })?;
        Ok(Self { output })
    }

    fn reserve_append(&mut self, length: usize) -> Result<(), WriteError> {
        self.output
            .len()
            .checked_add(length)
            .ok_or(WriteError::LengthOverflow {
                field: "output buffer",
            })?;
        self.output
            .try_reserve(length)
            .map_err(|source: TryReserveError| WriteError::Allocation { source })
    }

    /// Appends bytes after validating size arithmetic and capacity.
    pub(crate) fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), WriteError> {
        self.reserve_append(bytes.len())?;
        self.output.extend_from_slice(bytes);
        Ok(())
    }

    /// Appends one byte.
    pub(crate) fn write_u8(&mut self, value: u8) -> Result<(), WriteError> {
        self.write_bytes(&value.to_le_bytes())
    }

    /// Appends an unsigned little-endian 16-bit integer.
    pub(crate) fn write_u16_le(&mut self, value: u16) -> Result<(), WriteError> {
        self.write_bytes(&value.to_le_bytes())
    }

    /// Appends an unsigned little-endian 32-bit integer.
    pub(crate) fn write_u32_le(&mut self, value: u32) -> Result<(), WriteError> {
        self.write_bytes(&value.to_le_bytes())
    }

    /// Appends a signed little-endian 32-bit integer.
    pub(crate) fn write_i32_le(&mut self, value: i32) -> Result<(), WriteError> {
        self.write_bytes(&value.to_le_bytes())
    }

    /// Appends an unsigned little-endian 64-bit integer.
    pub(crate) fn write_u64_le(&mut self, value: u64) -> Result<(), WriteError> {
        self.write_bytes(&value.to_le_bytes())
    }

    /// Returns completed owned output.
    pub(crate) fn finish(self) -> Vec<u8> {
        self.output
    }
}
