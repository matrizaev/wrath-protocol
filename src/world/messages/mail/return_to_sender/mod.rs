//! Wire message: `CMSG_MAIL_RETURN_TO_SENDER` (C→S), opcode `0x0248`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server `CMSG_MAIL_RETURN_TO_SENDER` body (`0x0248`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMailReturnToSender {
    mailbox: Guid,
    mail_id: u32,
    original_sender: Guid,
}

impl CmsgMailReturnToSender {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0248;

    /// Creates a return request including original sender GUID echoed by client.
    pub const fn new(mailbox: Guid, mail_id: u32, original_sender: Guid) -> Self {
        Self {
            mailbox,
            mail_id,
            original_sender,
        }
    }

    /// Mailbox GUID.
    pub const fn mailbox(self) -> Guid {
        self.mailbox
    }

    /// Mail identifier.
    #[must_use]
    pub const fn mail_id(self) -> u32 {
        self.mail_id
    }

    /// Original sender GUID echoed in the request.
    pub const fn original_sender(self) -> Guid {
        self.original_sender
    }

    /// Decodes one complete 20-byte body.
    ///
    /// # Errors
    /// Returns a typed read error on truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let value = Self {
            mailbox: Guid::new(reader.read_u64_le()?),
            mail_id: reader.read_u32_le()?,
            original_sender: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(value)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        20
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.mailbox.value())?;
        writer.write_u32_le(self.mail_id)?;
        writer.write_u64_le(self.original_sender.value())?;
        Ok(writer.finish())
    }
}
