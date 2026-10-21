//! Wire message: client `MSG_QUERY_NEXT_MAIL_TIME` (C→S), opcode `0x0284`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client-to-server `MSG_QUERY_NEXT_MAIL_TIME` body (`0x0284`), empty.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQueryNextMailTime;

impl CmsgQueryNextMailTime {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0284;

    /// Decodes the native empty body and rejects every trailing byte.
    ///
    /// # Errors
    /// Returns a typed read error if input is nonempty.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes the empty body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if empty output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let writer = Writer::with_capacity(self.encoded_body_len())?;
        Ok(writer.finish())
    }
}
