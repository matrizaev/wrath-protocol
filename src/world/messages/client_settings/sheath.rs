//! Client-to-server sheathed-state request (`CMSG_SET_SHEATHED`, opcode `0x01E0`).

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client-to-server sheathed-state request preserving the raw u32 value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetSheathed {
    state: u32,
}

impl CmsgSetSheathed {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01E0;

    /// Creates a request preserving the raw numeric state.
    pub const fn new(state: u32) -> Self {
        Self { state }
    }

    /// Returns raw sheathed-state word.
    #[must_use]
    pub const fn state(&self) -> u32 {
        self.state
    }

    /// Decodes exactly one little-endian u32.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let state = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { state })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(4)
    }

    /// Encodes the state as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.state)?;
        Ok(writer.finish())
    }
}
