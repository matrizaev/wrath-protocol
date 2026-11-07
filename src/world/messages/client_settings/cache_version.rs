//! Server-to-client client-cache version message.

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server client-cache version (`SMSG_CLIENTCACHE_VERSION`, opcode `0x04AB`).
///
/// Body is one raw little-endian u32. The codec preserves version values without
/// applying cache invalidation or application-version policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgClientcacheVersion {
    version: u32,
}

impl SmsgClientcacheVersion {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04AB;

    /// Creates a message preserving the raw cache-version word.
    pub const fn new(version: u32) -> Self {
        Self { version }
    }

    /// Returns the raw cache-version word.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Decodes exactly one little-endian u32 body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ClientSettingsError> {
        Ok(Self {
            version: reader.read_u32_le()?,
        })
    }

    /// Returns the fixed four-byte body length.
    ///
    /// # Errors
    /// This fixed-width length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(4)
    }

    /// Encodes the raw version word as little-endian u32, without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.version)?;
        Ok(writer.finish())
    }
}
