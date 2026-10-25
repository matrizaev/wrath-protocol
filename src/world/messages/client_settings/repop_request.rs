//! Client-to-server repop request (`CMSG_REPOP_REQUEST`, opcode `0x015A`).

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client-to-server repop request with its raw one-byte field.
///
/// Native build 12340 constructs this byte from a boolean sender argument, so
/// stock-client output is `0` or `1`. The field's application meaning is not
/// established; decoding preserves every wire value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRepopRequest {
    unknown: u8,
}

impl CmsgRepopRequest {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x015A;

    /// Creates a request preserving the raw wire byte.
    pub const fn new(unknown: u8) -> Self {
        Self { unknown }
    }

    /// Returns raw request byte.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }

    /// Decodes exactly one byte.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let unknown = reader.read_u8()?;
        reader.finish()?;
        Ok(Self { unknown })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(1)
    }

    /// Encodes the raw request byte.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}
