//! Server-to-client tutorial state (`SMSG_TUTORIAL_FLAGS`, opcode `0x00FD`).

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Eight little-endian tutorial words sent by the server.
///
/// Native server output and both pinned source contracts use a fixed 32-byte
/// body. Native client receiver consumes its remaining body region, but that
/// permissive read does not change server output layout.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTutorialFlags {
    tutorial_data: [u32; 8],
}

impl SmsgTutorialFlags {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x00FD;

    /// Creates a tutorial state from eight raw u32 words.
    pub const fn new(tutorial_data: [u32; 8]) -> Self {
        Self { tutorial_data }
    }

    /// Returns the eight raw tutorial words.
    #[must_use]
    pub const fn tutorial_data(&self) -> &[u32; 8] {
        &self.tutorial_data
    }

    /// Decodes one complete fixed 32-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let mut tutorial_data = [0_u32; 8];
        for word in &mut tutorial_data {
            *word = reader.read_u32_le()?;
        }
        reader.finish()?;
        Ok(Self { tutorial_data })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(32)
    }

    /// Encodes eight little-endian u32 words without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(32)?;
        for word in self.tutorial_data {
            writer.write_u32_le(word)?;
        }
        Ok(writer.finish())
    }
}
