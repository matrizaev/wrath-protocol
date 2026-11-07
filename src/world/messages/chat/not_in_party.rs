//! Not-in-party chat error notification (`SMSG_CHAT_NOT_IN_PARTY`, opcode `0x0299`).

use super::ChatError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification carrying one raw chat error code.
///
/// Native receiver reads one u32 and uses selected values for UI messages. The
/// codec preserves all values without interpreting that application mapping.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChatNotInParty {
    error_code: u32,
}

impl SmsgChatNotInParty {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0299;

    /// Creates a notification preserving the raw error code.
    pub const fn new(error_code: u32) -> Self {
        Self { error_code }
    }

    /// Returns the raw error code.
    #[must_use]
    pub const fn error_code(&self) -> u32 {
        self.error_code
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    /// Decodes one message from a shared reader, leaving following bytes untouched.
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ChatError> {
        Ok(Self::new(reader.read_u32_le()?))
    }

    /// Returns fixed four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw error code as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.error_code)?;
        Ok(writer.finish())
    }
}
