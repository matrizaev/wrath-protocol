use std::collections::TryReserveError;

use super::PrimitiveError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Owned raw bytes stored without their required wire NUL terminator.
///
/// Values are not interpreted as UTF-8. Field-specific protocol boundaries
/// apply limits separately; this shared primitive has no global byte cap.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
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
        let mut owned = Vec::new();
        owned
            .try_reserve_exact(bytes.len())
            .map_err(|source: TryReserveError| PrimitiveError::Allocation { source })?;
        owned.extend_from_slice(bytes);
        Ok(Self { bytes: owned })
    }

    /// Borrows the field bytes, excluding its wire NUL terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Reads borrowed bytes through the first NUL in the reader's current bound.
    pub(crate) fn read_terminated_bytes<'a>(
        reader: &mut Reader<'a>,
    ) -> Result<&'a [u8], PrimitiveError> {
        Ok(reader.c_string()?)
    }

    /// Writes this value followed by its NUL terminator.
    pub(crate) fn write_terminated(&self, writer: &mut Writer) -> Result<(), PrimitiveError> {
        writer.write_bytes(&self.bytes)?;
        writer.write_u8(0)?;
        Ok(())
    }

    /// Returns the checked encoded length including one NUL terminator.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::LengthOverflow`] if terminator addition
    /// cannot be represented by `usize`.
    pub fn encoded_len(&self) -> Result<usize, PrimitiveError> {
        self.bytes
            .len()
            .checked_add(1)
            .ok_or(PrimitiveError::LengthOverflow {
                field: "NUL-terminated string",
            })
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
