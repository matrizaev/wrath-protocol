//! Tutorial messages, including the server-to-client bitmap remainder (`0x00FD`).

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
    pub const OPCODE: u32 = 0x00FE;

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
    ///
    /// # Errors
    /// This fixed-width length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(4)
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
    pub const OPCODE: u32 = 0x00FF;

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
    ///
    /// # Errors
    /// This empty-body length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(0)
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
    pub const OPCODE: u32 = 0x0100;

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
    ///
    /// # Errors
    /// This empty-body length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(0)
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}

/// Tutorial bitmap bytes from the complete remainder of `SMSG_TUTORIAL_FLAGS`.
///
/// The native client consumes every remaining body byte and loads it into
/// dynamically sized tutorial bitfields. `AzerothCore` and pinned
/// `wow_messages` emit conventional eight-u32 (32-byte) form, but native receiver does not
/// establish that as a validity bound. Bytes need not end on a u32 boundary.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTutorialFlags {
    tutorial_data: Vec<u8>,
}

impl SmsgTutorialFlags {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x00FD;

    /// Creates tutorial bitmap data from owned wire bytes.
    pub const fn new(tutorial_data: Vec<u8>) -> Self {
        Self { tutorial_data }
    }

    /// Returns the packed tutorial bitmap bytes.
    #[must_use]
    pub fn tutorial_data(&self) -> &[u8] {
        &self.tutorial_data
    }

    /// Decodes all supplied bytes as the tutorial bitmap remainder.
    ///
    /// Every input length is a complete body because native handler consumes
    /// the enclosing remainder. Allocation failure is reported before a value
    /// is returned.
    ///
    /// # Errors
    /// Returns typed allocation or reader errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ClientSettingsError> {
        let remaining = reader.remaining()?;
        let tutorial_data = reader.take_owned(remaining)?;
        Ok(Self { tutorial_data })
    }

    /// Returns exact body length in bytes.
    ///
    /// # Errors
    /// This length calculation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(self.tutorial_data.len())
    }

    /// Encodes the packed tutorial bitmap without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(self.tutorial_data.len())?;
        writer.write_bytes(&self.tutorial_data)?;
        Ok(writer.finish())
    }
}
