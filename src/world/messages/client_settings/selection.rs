//! Client-to-server full-GUID target selection (`CMSG_SET_SELECTION`, opcode `0x013D`).

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Target selection containing one complete little-endian u64 GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetSelection {
    target: Guid,
}

impl CmsgSetSelection {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x013D;

    /// Creates a target-selection request.
    pub const fn new(target: Guid) -> Self {
        Self { target }
    }

    /// Returns selected full GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let target = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { target })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(8)
    }

    /// Encodes one full little-endian u64 GUID without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
