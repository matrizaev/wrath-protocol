//! Wire message: `CMSG_GET_MAIL_LIST` (C→S), opcode `0x023A`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server `CMSG_GET_MAIL_LIST` body (`0x023A`): mailbox GUID, 8 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGetMailList {
    mailbox: Guid,
}

impl CmsgGetMailList {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x023A;

    /// Creates a mailbox-list request.
    pub const fn new(mailbox: Guid) -> Self {
        Self { mailbox }
    }

    /// Mailbox GUID.
    pub const fn mailbox(self) -> Guid {
        self.mailbox
    }

    /// Decodes one complete body; trailing bytes are rejected.
    ///
    /// # Errors
    /// Returns a typed read error on truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let mailbox = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { mailbox })
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.mailbox.value())?;
        Ok(writer.finish())
    }
}
