use super::ChannelError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Clears channel watch (`CMSG_CLEAR_CHANNEL_WATCH`, opcode `0x03F3`).
///
/// Native sender writes opcode and no body fields. This differs from the
/// pinned wowm `CString` declaration and `AzerothCore`'s channel-name read.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgClearChannelWatch;

impl CmsgClearChannelWatch {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03F3;

    /// Decodes the required empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChannelError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns empty body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes empty body.
    ///
    /// # Errors
    /// Returns allocation failure. No partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChannelError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
