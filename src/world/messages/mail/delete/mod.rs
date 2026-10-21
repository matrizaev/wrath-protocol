//! Wire message: `CMSG_MAIL_DELETE` (C→S), opcode `0x0249`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server `CMSG_MAIL_DELETE` body (`0x0249`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMailDelete {
    mailbox: Guid,
    mail_id: u32,
    raw_parameter: u32,
}

impl CmsgMailDelete {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0249;

    /// Creates a deletion/action request. Final u32 is preserved raw; native
    /// send paths emit 0, 1, 2, or 3 for different mail operations.
    pub const fn new(mailbox: Guid, mail_id: u32, raw_parameter: u32) -> Self {
        Self {
            mailbox,
            mail_id,
            raw_parameter,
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

    /// Final raw u32; native send paths vary it by operation.
    #[must_use]
    pub const fn raw_parameter(self) -> u32 {
        self.raw_parameter
    }

    /// Decodes one complete 16-byte body.
    ///
    /// # Errors
    /// Returns a typed read error on truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let value = Self {
            mailbox: Guid::new(reader.read_u64_le()?),
            mail_id: reader.read_u32_le()?,
            raw_parameter: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        16
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.mailbox.value())?;
        writer.write_u32_le(self.mail_id)?;
        writer.write_u32_le(self.raw_parameter)?;
        Ok(writer.finish())
    }
}
