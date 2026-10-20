//! Server-to-client tutorial state (`SMSG_TUTORIAL_FLAGS`, opcode `0x00FD`).

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client-to-server request to flag one raw tutorial identifier.
///
/// The body is one little-endian u32. Tutorial indexing and eligibility remain
/// application semantics; codec preserves all values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTutorialFlag {
    tutorial_flag: u32,
}

impl CmsgTutorialFlag {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x00FE;

    /// Creates a request preserving the raw tutorial word.
    pub const fn new(tutorial_flag: u32) -> Self {
        Self { tutorial_flag }
    }

    /// Returns the raw tutorial word.
    #[must_use]
    pub const fn tutorial_flag(&self) -> u32 {
        self.tutorial_flag
    }

    /// Decodes exactly one little-endian u32.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let tutorial_flag = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { tutorial_flag })
    }

    /// Returns the fixed four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the tutorial word as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.tutorial_flag)?;
        Ok(writer.finish())
    }
}

/// Client-to-server request to clear tutorial state (`CMSG_TUTORIAL_CLEAR`).
///
/// Native sender emits an empty body.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTutorialClear;

impl CmsgTutorialClear {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x00FF;

    /// Constructs an empty clear request.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes exactly an empty body.
    ///
    /// # Errors
    /// Returns trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns the empty body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}

/// Client-to-server request to reset tutorial state (`CMSG_TUTORIAL_RESET`).
///
/// Native sender emits an empty body.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTutorialReset;

impl CmsgTutorialReset {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0100;

    /// Constructs an empty reset request.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes exactly an empty body.
    ///
    /// # Errors
    /// Returns trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns the empty body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}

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
